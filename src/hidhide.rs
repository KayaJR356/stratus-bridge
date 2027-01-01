//! HidHide ile gerçek kolu diğer programlardan gizler.
//! Kullanıcının HidHide'daki başka kayıtlarına dokunmaz.
use crate::multisz::{decode, encode, with};
use crate::shared::*;
use crate::settings;
use crate::win::w;
use std::path::PathBuf;
use std::sync::{atomic::Ordering::Relaxed, Mutex};
use std::{mem, ptr};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::*;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, QueryFullProcessImageNameW};
use windows_sys::Win32::System::IO::DeviceIoControl;

const fn ctl(n: u32) -> u32 {
    32769 << 16 | 1 << 14 | n << 2
}
const GET_APPS: u32 = ctl(2048);
const GET_DEVICES: u32 = ctl(2050);
const GET_ACTIVE: u32 = ctl(2052);
const GET_INVERSE: u32 = ctl(2054);
const ADD_SESSION: u32 = ctl(2056);
const CLEAR_SESSION: u32 = ctl(2057);

/// Bağlı kolun aygıt kimliği
static DEVICE: Mutex<Option<String>> = Mutex::new(None);
#[derive(Clone, PartialEq)]
enum Applied {
    No,
    /// Kayıt süreçle birlikte kendiliğinden silinir
    Session(String),
    /// Kalıcı listeye eklendi; çıkışta biz sileriz
    Listed(String),
}
static APPLIED: Mutex<Applied> = Mutex::new(Applied::No);

struct Ctl(HANDLE);
impl Drop for Ctl {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

impl Ctl {
    fn open() -> Result<Ctl, u32> {
        // Denetim aygıtını aynı anda tek program açabilir; kısa meşguliyeti bekle
        for i in 0.. {
            let h = unsafe { CreateFileW(w("\\\\.\\HidHide").as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, ptr::null(), OPEN_EXISTING, 0, ptr::null_mut()) };
            if h != INVALID_HANDLE_VALUE {
                return Ok(Ctl(h));
            }
            let e = unsafe { GetLastError() };
            if e != ERROR_ACCESS_DENIED || i == 5 {
                return Err(e);
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        unreachable!()
    }
    fn call(&self, code: u32, input: &[u8], out: &mut [u8]) -> Result<usize, u32> {
        let mut n = 0u32;
        let p = |v: *const u8, len: usize| if len == 0 { ptr::null() } else { v };
        let ok = unsafe {
            DeviceIoControl(self.0, code, p(input.as_ptr(), input.len()) as *const _, input.len() as u32, p(out.as_ptr(), out.len()) as *mut _, out.len() as u32, &mut n, ptr::null_mut())
        };
        if ok == 0 { Err(unsafe { GetLastError() }) } else { Ok(n as usize) }
    }
    fn flag(&self, code: u32) -> Result<bool, u32> {
        let mut b = [0u8];
        self.call(code, &[], &mut b)?;
        Ok(b[0] != 0)
    }
    fn list(&self, code: u32) -> Result<Vec<String>, u32> {
        let n = self.call(code, &[], &mut [])?;
        let mut b = vec![0u8; n];
        let n = self.call(code, &[], &mut b)?;
        Ok(decode(&b[..n].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()))
    }
    fn set(&self, code: u32, list: &[String]) -> Result<(), u32> {
        let b: Vec<u8> = encode(list).iter().flat_map(|c| c.to_le_bytes()).collect();
        self.call(code, &b, &mut []).map(|_| ())
    }
    /// "Ayarla" kodu her zaman "oku" kodunun bir fazlasıdır.
    fn ensure(&self, get: u32, item: &str, present: bool) -> Result<bool, u32> {
        match with(&self.list(get)?, item, present) {
            Some(v) => self.set(get + 4, &v).map(|_| true),
            None => Ok(false),
        }
    }
}

/// Çekirdeğin gördüğü biçimde (\Device\HarddiskVolume..) program yolu
pub fn own_path() -> Option<String> {
    // Güncelleme sırasında dosyanın adı değişir; açılıştaki yol geçerlidir
    static P: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    P.get_or_init(image_path).clone()
}

fn image_path() -> Option<String> {
    let mut b = [0u16; 2048];
    let mut n = b.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(GetCurrentProcess(), 1, b.as_mut_ptr(), &mut n) };
    (ok != 0).then(|| String::from_utf16_lossy(&b[..n as usize]))
}

/// Kalıcı listeye eklediğimiz kaydın notu: program beklenmedik kapanırsa sonraki açılışta temizlenir.
/// 1. satır aygıt, 2. satır HidHide'ı biz mi etkinleştirdik
fn note() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("StratusBridge").join("gizlenen.txt"))
}

fn hide(c: &Ctl, dev: &str) -> Result<Applied, u32> {
    // Önce kendimize izin, sonra gizleme; yoksa kolu biz de okuyamayız.
    let me = own_path().ok_or(ERROR_PATH_NOT_FOUND)?;
    let inverse = c.flag(GET_INVERSE)?;
    c.ensure(GET_APPS, &me, !inverse)?;
    let was_active = c.flag(GET_ACTIVE)?;
    let dev_list = [dev.to_string()];
    let applied = if c.set(ADD_SESSION, &dev_list).is_ok() {
        Applied::Session(dev.into())
    } else if with(&c.list(GET_DEVICES)?, dev, true).is_some() {
        let p = note().ok_or(ERROR_PATH_NOT_FOUND)?;
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        std::fs::write(&p, format!("{dev}\n{}", !was_active as u8)).map_err(|_| ERROR_WRITE_FAULT)?;
        c.ensure(GET_DEVICES, dev, true)?;
        Applied::Listed(dev.into())
    } else {
        // Kullanıcı HidHide'da zaten gizlemiş: silmek bize düşmez
        Applied::Session(dev.into())
    };
    if !was_active {
        c.call(GET_ACTIVE + 4, &[1], &mut [])?;
    }
    Ok(applied)
}

fn unhide(c: &Ctl) -> Result<(), u32> {
    let _ = c.call(CLEAR_SESSION, &[], &mut []);
    if let Some((p, t)) = note().and_then(|p| std::fs::read_to_string(&p).ok().map(|t| (p, t))) {
        let mut l = t.lines();
        if let Some(dev) = l.next() {
            c.ensure(GET_DEVICES, dev, false)?;
        }
        if l.next() == Some("1") && c.list(GET_DEVICES)?.is_empty() {
            c.call(GET_ACTIVE + 4, &[0], &mut [])?;
        }
        let _ = std::fs::remove_file(p);
    }
    Ok(())
}

pub fn installed() -> bool {
    !matches!(Ctl::open(), Err(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND))
}

pub fn device() -> Option<String> {
    DEVICE.lock().unwrap().clone()
}

pub fn set_device(dev: Option<String>) {
    *DEVICE.lock().unwrap() = dev;
}

/// Ayara ve bağlı kola göre gizlemeyi uygular veya kaldırır. Yeni uygulandıysa true.
pub fn sync() -> bool {
    let mut applied = APPLIED.lock().unwrap();
    let want = settings::get().hide.then(|| DEVICE.lock().unwrap().clone()).flatten();
    let on = settings::get().hide;
    let mut fresh = false;
    let state = match Ctl::open() {
        Err(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND) => H_NONE,
        Err(_) => H_BUSY,
        Ok(c) => {
            let r = match (&want, &*applied) {
                (Some(d), Applied::Session(a) | Applied::Listed(a)) if d == a => Ok(None),
                (Some(d), _) => unhide(&c).and_then(|_| hide(&c, d)).map(Some),
                // Kol kısa süre koptuysa gizleme kalsın; yalnızca kapatılınca kaldır
                (None, _) if on => Ok(None),
                (None, _) => unhide(&c).map(|_| Some(Applied::No)),
            };
            match r {
                Ok(n) => {
                    if let Some(n) = n {
                        fresh = n != Applied::No;
                        *applied = n;
                    }
                    if !on {
                        H_OFF
                    } else if want.is_none() {
                        H_WAIT
                    } else if fresh && crate::shared::state() != CONNECTED {
                        H_RECONNECT
                    } else if HIDE.load(Relaxed) == H_RECONNECT {
                        H_RECONNECT
                    } else {
                        H_ACTIVE
                    }
                }
                Err(_) => H_BUSY,
            }
        }
    };
    set_hide(state);
    fresh
}

pub fn set_hide(s: u32) {
    HIDE.store(s, Relaxed);
    repaint();
}

/// Çıkışta gerçek kolu yeniden görünür yapar.
pub fn release() {
    let Ok(mut a) = APPLIED.try_lock() else { return };
    if let (true, Ok(c)) = (*a != Applied::No, Ctl::open()) {
        let _ = unhide(&c);
        *a = Applied::No;
    }
    mem::drop(a);
}

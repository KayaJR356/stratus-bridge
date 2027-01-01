//! Yeni sürümü GitHub'dan bulur, doğrular ve çalışan programın yerine koyar.
use crate::i18n::{tr, trf};
use crate::release::{self, Release, MAX_SIZE, REPO};
use crate::shared::*;
use crate::{net, settings, tray};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use windows_sys::Win32::Storage::FileSystem::{SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN};

pub const PROBE: &str = "--deneme";
pub const PROBE_OK: i32 = 42;

static EXE: OnceLock<PathBuf> = OnceLock::new();
/// Aynı anda tek denetleme/indirme
static BUSY: Mutex<()> = Mutex::new(());

/// İndirilen ve değiştirilen dosyaların durduğu, kullanıcının görmediği klasör
pub fn store() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("StratusBridge"))
}

/// Önceki güncellemeden kalan dosyaları siler. Hepsi gittiyse true.
fn clean() -> bool {
    // 0.5.0 ve öncesi eski dosyayı programın yanına bırakıyordu
    let mut list: Vec<PathBuf> = EXE.get().map(|e| vec![e.with_extension("eski.exe"), e.with_extension("yeni.exe")]).unwrap_or_default();
    if let Some(d) = store().and_then(|d| std::fs::read_dir(d).ok()) {
        list.extend(d.flatten().filter(|f| {
            let n = f.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".exe") && (n.starts_with("eski") || n.starts_with("yeni"))
        }).map(|f| f.path()));
    }
    list.iter().filter(|p| p.exists() && std::fs::remove_file(p).is_err()).count() == 0
}

fn latest() -> Result<Option<Release>, String> {
    match net::get("api.github.com", &format!("/repos/{REPO}/releases/latest"), 4 << 20, |_| ()) {
        Ok(j) => release::parse(&j, release::CURRENT).map_err(String::from),
        // Hiç sürüm yayınlanmamış
        Err(net::Error::Http(404)) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn fetch(r: &Release) -> Result<(), String> {
    let data = net::get("github.com", &r.path(), r.size.min(MAX_SIZE) as usize, |p| set_update(Update::Downloading(p))).map_err(|e| e.to_string())?;
    if !net::sha256_is(&data[..], &r.sha256) {
        return Err(tr("İnen güncelleme doğrulanamadı, kurulmadı.").into());
    }
    if !r.marked_in(&data) {
        return Err(trf("Yayınlanan dosya {} sürümü değil, kurulmadı.", &[&r.name()]));
    }
    swap(&data).map_err(|e| trf("Güncelleme kurulamadı, mevcut sürüm çalışmaya devam ediyor. ({})", &[&e]))
}

/// Windows çalışan bir exe'nin silinmesine izin vermez ama taşınmasına verir.
fn swap(data: &[u8]) -> std::io::Result<()> {
    let exe = EXE.get().ok_or(std::io::ErrorKind::NotFound)?;
    if let Some(d) = store() {
        let id = std::process::id();
        if std::fs::create_dir_all(&d).is_ok() && replace(data, exe, &d.join(format!("yeni-{id}.exe")), &d.join(format!("eski-{id}.exe"))).is_ok() {
            return Ok(());
        }
    }
    // Program başka bir sürücüdeyse dosya oraya taşınamaz: yanında, gizli olarak durur
    let old = exe.with_extension("eski.exe");
    let _ = std::fs::remove_file(&old);
    replace(data, exe, &exe.with_extension("yeni.exe"), &old)?;
    unsafe { SetFileAttributesW(crate::win::w(&old.to_string_lossy()).as_ptr(), FILE_ATTRIBUTE_HIDDEN) };
    Ok(())
}

/// Yeni dosyayı kurmadan önce bir kez çalıştırır. Açılırken çöken bir sürüm
/// çalışan programın yerine geçmesin.
fn works(exe: &Path) -> bool {
    let Ok(mut c) = std::process::Command::new(exe).arg(PROBE).spawn() else { return false };
    for _ in 0..300 {
        match c.try_wait() {
            Ok(Some(s)) => return s.code() == Some(PROBE_OK),
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => break,
        }
    }
    let _ = c.kill();
    let _ = c.wait();
    false
}

fn replace(data: &[u8], exe: &Path, new: &Path, old: &Path) -> std::io::Result<()> {
    let write = || {
        let mut f = std::fs::File::create(new)?;
        f.write_all(data)?;
        f.sync_all()
    };
    let probe = || if works(new) { Ok(()) } else { Err(std::io::Error::other(tr("yeni sürüm bu bilgisayarda açılmadı"))) };
    let r = write().and_then(|_| probe()).and_then(|_| std::fs::rename(exe, old)).and_then(|_| {
        std::fs::rename(new, exe).inspect_err(|_| {
            // Yarıda kaldı: çalışan sürümü yerine geri koy
            let _ = std::fs::rename(old, exe);
        })
    });
    if r.is_err() {
        let _ = std::fs::remove_file(new);
    }
    r
}

/// `quiet`: arka plan denetimi; sorun olursa kullanıcıyı rahatsız etmez, sonra yine dener.
fn run(quiet: bool) {
    let Ok(_g) = BUSY.try_lock() else { return };
    if matches!(*UPDATE.lock().unwrap(), Update::Ready(_)) {
        return;
    }
    if !quiet {
        set_update(Update::Checking);
    }
    let r = latest().and_then(|r| match r {
        None => Ok(Update::Latest),
        Some(r) => fetch(&r).map(|_| Update::Ready(r.name())),
    });
    set_update(match r {
        Ok(u) => u,
        Err(_) if quiet => Update::Idle,
        Err(e) => Update::Failed(e),
    });
}

pub fn check_now() {
    std::thread::spawn(|| run(false));
}

/// Yeni sürümü başlatıp bu kopyayı kapatır. Dosya zaten yerindedir.
pub fn restart() {
    let window = CTX.lock().unwrap().is_some();
    let mut c = std::process::Command::new(EXE.get().unwrap());
    c.arg("--guncellendi");
    if !window {
        c.arg("--tepsi");
    }
    match c.spawn() {
        Ok(_) => tray::quit(),
        Err(e) => set_update(Update::Failed(trf("Yeni sürüm başlatılamadı. Programı kapatıp aç. ({})", &[&e]))),
    }
}

/// Oyunu bölmemek için: kol bağlı değil, pencere kapalı, sürücü kurulumu yok.
fn idle() -> bool {
    !matches!(state(), CONNECTED | CONNECTED_SHARED)
        && CTX.lock().unwrap().is_none()
        && !INSTALL.lock().unwrap().iter().any(|i| matches!(i, Install::Downloading(_) | Install::Running))
}

pub fn start() {
    let _ = std::env::current_exe().map(|e| EXE.set(e));
    std::thread::spawn(|| {
        // Eski kopya kapanana kadar silinemeyebilir
        for _ in 0..20 {
            if clean() {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        let tick = Duration::from_secs(if cfg!(feature = "selftest") { 1 } else { 30 });
        loop {
            if settings::get().auto_update {
                run(true);
            }
            // 6 saatte bir denetle; hazır sürüme kol 2 dakikadır kapalıysa geç
            let mut calm = 0;
            for _ in 0..720 {
                std::thread::sleep(tick);
                // İndirme sürerken dokunma; hazır sürüm beklerken eski dosya zaten çalışıyor
                if let Ok(_g) = BUSY.try_lock() {
                    if !matches!(*UPDATE.lock().unwrap(), Update::Ready(_)) {
                        clean();
                    }
                }
                calm = if idle() { calm + 1 } else { 0 };
                if calm >= 4 && settings::get().auto_update && matches!(*UPDATE.lock().unwrap(), Update::Ready(_)) {
                    restart();
                    return;
                }
            }
        }
    });
}

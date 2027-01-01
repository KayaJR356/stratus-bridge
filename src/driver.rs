//! ViGEmBus'ı resmî adresten indirir, doğrular ve kurucusunu başlatır.
use crate::i18n::{tr, trf};
use crate::shared::{set_install, state, Install, BUS_ERROR, HIDHIDE, INSTALL, NO_BUS};
use crate::net;
use crate::win::w;
use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::mem;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const HOST: &str = "github.com";

struct Package {
    file: &'static str,
    path: &'static str,
    size: usize,
    /// Nefarius Software Solutions imzası doğrulanmış kurucunun SHA-256'sı
    sha256: &'static str,
}
/// shared::VIGEM, shared::HIDHIDE sırası
const PACKAGES: [Package; 2] = [
    Package {
        file: "ViGEmBus_1.22.0_x64_x86_arm64.exe",
        path: "/nefarius/ViGEmBus/releases/download/v1.22.0/ViGEmBus_1.22.0_x64_x86_arm64.exe",
        size: 6_278_576,
        sha256: "89220a7865076b342892f98865f3499fb7c4cfd673159e89d352c360fd014c6a",
    },
    Package {
        file: "HidHide_1.5.230_x64.exe",
        path: "/nefarius/HidHide/releases/download/v1.5.230.0/HidHide_1.5.230_x64.exe",
        size: 8_078_016,
        sha256: "f4bbbcb82e6258641b887c74bc81c4c5f66e4aa811808dfc304347687b7605f6",
    },
];

/// Dosyayı yazar ve doğrulanmış hâlini değiştirilemeyecek şekilde açık tutar.
pub fn download(which: usize, progress: impl Fn(f32)) -> Result<(PathBuf, std::fs::File), String> {
    let pkg = &PACKAGES[which];
    let data = net::get(HOST, pkg.path, pkg.size, progress).map_err(|e| e.to_string())?;
    if !net::sha256_is(&data[..], pkg.sha256) {
        return Err(tr("İnen dosya doğrulanamadı, kurulum durduruldu. Tekrar dene.").into());
    }
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(tr("Kullanıcı klasörü bulunamadı."))?).join("StratusBridge");
    let path = dir.join(pkg.file);
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(&dir)?;
        let mut f = std::fs::File::create(&path)?;
        f.write_all(&data)?;
        f.sync_all()
    };
    write().map_err(|e| trf("Dosya kaydedilemedi: {}", &[&e]))?;
    let hold = std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(&path).map_err(|e| trf("Dosya açılamadı: {}", &[&e]))?;
    if !net::sha256_is(&hold, pkg.sha256) {
        return Err(tr("Kaydedilen dosya doğrulanamadı, kurulum durduruldu.").into());
    }
    Ok((path, hold))
}

fn launch(path: &Path) -> Result<u32, String> {
    unsafe {
        let (verb, file) = (w("runas"), w(&path.to_string_lossy()));
        let mut i: SHELLEXECUTEINFOW = mem::zeroed();
        i.cbSize = mem::size_of_val(&i) as u32;
        i.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        i.lpVerb = verb.as_ptr();
        i.lpFile = file.as_ptr();
        i.nShow = SW_SHOWNORMAL;
        if ShellExecuteExW(&mut i) == 0 {
            return Err(match GetLastError() {
                ERROR_CANCELLED => tr("Yönetici izni verilmedi. Kurulum için izin gerekiyor.").into(),
                e => trf("Kurulum başlatılamadı. (kod {})", &[&e]),
            });
        }
        let mut code = 0u32;
        if !i.hProcess.is_null() {
            WaitForSingleObject(i.hProcess, INFINITE);
            GetExitCodeProcess(i.hProcess, &mut code);
            CloseHandle(i.hProcess);
        }
        Ok(code)
    }
}

/// Kurucunun sözüne değil, sürücünün gerçekten yanıt vermesine bakılır.
fn outcome(which: usize) -> Result<Install, String> {
    for _ in 0..20 {
        let ready = if which == HIDHIDE { crate::hidhide::installed() } else { !matches!(state(), NO_BUS | BUS_ERROR) };
        if ready {
            return Ok(Install::Done);
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    if which == HIDHIDE {
        let dir = std::env::var_os("ProgramFiles").map(|p| PathBuf::from(p).join("Nefarius Software Solutions").join("HidHide"));
        return if dir.is_some_and(|d| d.exists()) { Ok(Install::Reboot) } else { Err(tr("Kurulum tamamlanmadı.").into()) };
    }
    Err(tr("Kurulum bitti ama sürücü görünmüyor. Kurulumu iptal ettiysen tekrar dene, tamamladıysan bilgisayarı yeniden başlat.").into())
}

pub fn install(which: usize) {
    {
        let g = &mut INSTALL.lock().unwrap()[which];
        if matches!(*g, Install::Downloading(_) | Install::Running) {
            return;
        }
        *g = Install::Downloading(0.0);
    }
    std::thread::spawn(move || {
        let r = (|| {
            let (path, hold) = download(which, |p| set_install(which, Install::Downloading(p)))?;
            set_install(which, Install::Running);
            let code = launch(&path);
            drop(hold);
            let _ = std::fs::remove_file(&path);
            match code? {
                1641 | 3010 => Ok(Install::Reboot),
                1602 => Err(tr("Kurulum iptal edildi.").to_string()),
                _ => outcome(which),
            }
        })();
        set_install(which, r.unwrap_or_else(Install::Failed));
        if which == HIDHIDE {
            crate::hidhide::sync();
        }
    });
}

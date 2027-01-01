//! Yeni sürümü GitHub'dan bulur, doğrular ve çalışan programın yerine koyar.
use crate::release::{self, Release, MAX_SIZE, REPO};
use crate::shared::*;
use crate::{net, settings, tray};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

static EXE: OnceLock<PathBuf> = OnceLock::new();
/// Aynı anda tek denetleme/indirme
static BUSY: Mutex<()> = Mutex::new(());

fn old() -> Option<PathBuf> {
    Some(EXE.get()?.with_extension("eski.exe"))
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
        return Err("İnen güncelleme doğrulanamadı, kurulmadı.".into());
    }
    if !r.marked_in(&data) {
        return Err(format!("Yayınlanan dosya {} sürümü değil, kurulmadı.", r.name()));
    }
    swap(&data).map_err(|e| format!("Güncelleme program klasörüne yazılamadı. ({e})"))
}

/// Windows çalışan bir exe'nin silinmesine izin vermez ama adının değişmesine verir.
fn swap(data: &[u8]) -> std::io::Result<()> {
    let none = || std::io::Error::from(std::io::ErrorKind::NotFound);
    let exe = EXE.get().ok_or_else(none)?;
    let (new, old) = (exe.with_extension("yeni.exe"), old().ok_or_else(none)?);
    let write = || {
        let mut f = std::fs::File::create(&new)?;
        f.write_all(data)?;
        f.sync_all()
    };
    let r = write().and_then(|_| std::fs::rename(exe, &old)).and_then(|_| {
        std::fs::rename(&new, exe).inspect_err(|_| {
            // Yarıda kaldı: çalışan sürümü yerine geri koy
            let _ = std::fs::rename(&old, exe);
        })
    });
    if r.is_err() {
        let _ = std::fs::remove_file(&new);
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
        Err(e) => set_update(Update::Failed(format!("Yeni sürüm başlatılamadı. Programı kapatıp aç. ({e})"))),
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
        // Önceki güncellemeden kalan dosya; eski kopya kapanana kadar silinemeyebilir
        if let Some(o) = old() {
            for _ in 0..20 {
                if !o.exists() || std::fs::remove_file(&o).is_ok() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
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
                calm = if idle() { calm + 1 } else { 0 };
                if calm >= 4 && settings::get().auto_update && matches!(*UPDATE.lock().unwrap(), Update::Ready(_)) {
                    restart();
                    return;
                }
            }
        }
    });
}

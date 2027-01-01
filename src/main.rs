#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
#[cfg_attr(not(windows), allow(dead_code))]
mod calib;
#[cfg_attr(not(windows), allow(dead_code))]
mod chord;
mod gui;
mod i18n;
mod map;
#[cfg_attr(not(windows), allow(dead_code))]
mod release;
mod multisz;
mod settings;
mod shared;
#[cfg(windows)]
mod driver;
#[cfg(windows)]
mod hid;
#[cfg(windows)]
mod hidhide;
#[cfg(windows)]
mod instance;
#[cfg(windows)]
mod net;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod update;
#[cfg(windows)]
mod watch;
#[cfg(windows)]
mod win;
#[cfg(windows)]
mod worker;

#[cfg(windows)]
fn main() {
    // Güncelleyici yeni dosyanın bu bilgisayarda açıldığını böyle sınar
    if std::env::args().any(|a| a == update::PROBE) {
        std::process::exit(update::PROBE_OK);
    }
    #[cfg(feature = "selftest")]
    if std::env::args().any(|a| a == "--indirme-testi") {
        let r = [0, 1].map(|i| driver::download(i, |_| ()).map(|(p, f)| (p, f.metadata().unwrap().len())));
        let _ = std::fs::write("indirme-testi.txt", format!("{r:?}"));
        return;
    }
    std::hint::black_box(release::MARK);
    hidhide::own_path();
    if !instance::acquire(std::env::args().any(|a| a == "--guncellendi")) {
        return;
    }
    std::panic::set_hook(Box::new(|i| {
        // Beklenmedik hata olursa nedeni bulunabilsin
        if let Some(d) = std::env::var_os("APPDATA") {
            let _ = std::fs::write(std::path::Path::new(&d).join("StratusBridge").join("hata.txt"), format!("{} {i}", env!("CARGO_PKG_VERSION")));
        }
    }));
    settings::load(std::env::args().any(|a| a == "--guncellendi"));
    i18n::set(settings::get().lang);
    hidhide::sync();
    if win::autostart() {
        win::set_autostart(true); // exe taşındıysa yolu günceller
    }
    let (tx, rx) = std::sync::mpsc::channel();
    if !std::env::args().any(|a| a == "--tepsi") {
        let _ = tx.send(());
    }
    tray::prepare_main();
    tray::start(tx);
    update::start();
    watch::start();
    // Pencere kapalıyken yalnızca hafif tepsi kısmı çalışır; istenince yeniden açılır.
    loop {
        tray::wait_open(&rx);
        if let Err(e) = gui::run() {
            *shared::CTX.lock().unwrap() = None;
            win::message(&i18n::trf("Pencere açılamadı, ama kol çalışmaya devam ediyor.\n\n{}", &[&e]));
            continue;
        }
        if !settings::get().close_to_tray {
            tray::quit();
        } else {
            tray::closed();
        }
    }
}

/// Windows dışında yalnızca arayüz önizlemesi
#[cfg(not(windows))]
fn main() {
    use std::sync::atomic::Ordering::Relaxed;
    let a: Vec<String> = std::env::args().collect();
    let lang = if std::env::var("DIL").is_ok_and(|d| d == "en") { 2 } else { i18n::TR };
    i18n::set(lang);
    settings::CURRENT.lock().unwrap().lang = lang;
    shared::STATE.store(a.get(1).and_then(|s| s.parse().ok()).unwrap_or(shared::CONNECTED), Relaxed);
    if shared::state() == shared::CONNECTED {
        let raw = map::read(&[0xC4, 0xD8, 0x30, 0x60, 0x90, 0xB0, 0x20, 0x41, 0x00, 0x02, 0], &calib::DEFAULT_CENTER).unwrap();
        *shared::LIVE.lock().unwrap() = Some((raw, map::apply(&raw, &settings::Profile::default())));
        shared::BATTERY.store(80, Relaxed);
        let mut s = settings::CURRENT.lock().unwrap();
        s.add("yaris.exe", if i18n::english() { "Racing game" } else { "Yarış oyunu" }, 0);
        s.seen = release::CURRENT.into();
    }
    if let Some(h) = a.get(3).and_then(|s| s.parse().ok()) {
        shared::HIDE.store(h, Relaxed);
        settings::CURRENT.lock().unwrap().hide = h > 1;
    }
    match a.get(4).map(|s| s.as_str()) {
        Some("hazir") => shared::set_update(shared::Update::Ready("0.5.0".into())),
        Some("iniyor") => shared::set_update(shared::Update::Downloading(0.6)),
        Some("hata") => shared::set_update(shared::Update::Failed(i18n::trf("Bağlanılamadı. İnternet bağlantını kontrol edip tekrar dene. (kod {})", &[&12029]))),
        _ => {}
    }
    if a.get(4).is_some_and(|s| s == "profil") {
        shared::ACTIVE.store(1, Relaxed);
    }
    gui::run().unwrap();
}

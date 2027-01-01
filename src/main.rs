#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod gui;
mod map;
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
mod tray;
#[cfg(windows)]
mod win;
#[cfg(windows)]
mod worker;

#[cfg(windows)]
fn main() {
    #[cfg(feature = "selftest")]
    if std::env::args().any(|a| a == "--indirme-testi") {
        let r = [0, 1].map(|i| driver::download(i, |_| ()).map(|(p, f)| (p, f.metadata().unwrap().len())));
        let _ = std::fs::write("indirme-testi.txt", format!("{r:?}"));
        return;
    }
    if !tray::single_instance() {
        return;
    }
    std::panic::set_hook(Box::new(|i| {
        // Beklenmedik hata olursa nedeni bulunabilsin
        if let Some(d) = std::env::var_os("APPDATA") {
            let _ = std::fs::write(std::path::Path::new(&d).join("StratusBridge").join("hata.txt"), format!("{} {i}", env!("CARGO_PKG_VERSION")));
        }
    }));
    settings::load();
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
    // Pencere kapalıyken yalnızca hafif tepsi kısmı çalışır; istenince yeniden açılır.
    loop {
        tray::wait_open(&rx);
        if let Err(e) = gui::run() {
            *shared::CTX.lock().unwrap() = None;
            win::message(&format!("Pencere açılamadı, ama kol çalışmaya devam ediyor.\n\n{e}"));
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
    shared::STATE.store(a.get(1).and_then(|s| s.parse().ok()).unwrap_or(shared::CONNECTED), Relaxed);
    if shared::state() == shared::CONNECTED {
        let raw = map::read(&[0xC4, 0xD8, 0x30, 0x60, 0x90, 0xB0, 0x20, 0x41, 0x00, 0x02, 0]).unwrap();
        *shared::LIVE.lock().unwrap() = Some((raw, map::apply(&raw, &settings::get())));
    }
    if let Some(h) = a.get(3).and_then(|s| s.parse().ok()) {
        shared::HIDE.store(h, Relaxed);
        settings::CURRENT.lock().unwrap().hide = h > 1;
    }
    gui::run().unwrap();
}

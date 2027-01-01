//! Kolu okuyup sanal Xbox koluna aktaran iş parçacığı.
use crate::shared::*;
use crate::{hid, hidhide, map, settings};
use std::sync::atomic::Ordering::Relaxed;
use std::{thread::sleep, time::Duration};
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};

type Target = Xbox360Wired<Client>;

fn plug() -> Result<Target, vigem_client::Error> {
    let mut t = Xbox360Wired::new(Client::connect()?, TargetId::XBOX360_WIRED);
    t.plugin()?;
    t.wait_ready()?;
    Ok(t)
}

fn gamepad(p: map::Pad) -> XGamepad {
    XGamepad {
        buttons: XButtons { raw: p.buttons },
        left_trigger: p.lt,
        right_trigger: p.rt,
        thumb_lx: p.lx,
        thumb_ly: p.ly,
        thumb_rx: p.rx,
        thumb_ry: p.ry,
    }
}

pub fn run(changed: impl Fn()) {
    // Yalnızca geliştirme: kol ve sürücü olmadan gerçek hızda sahte veri
    #[cfg(feature = "selftest")]
    if std::env::args().any(|a| a == "--sahte-kol") {
        STATE.store(CONNECTED, Relaxed);
        changed();
        for i in 0u32.. {
            let t = i as f32 * 0.05;
            let b = [0xC4, (128.0 + 120.0 * t.cos()) as u8, (127.0 + 120.0 * t.sin()) as u8, 128, 127, i as u8, 0, 1 << (i / 60 % 2), 0, 0, 0];
            let raw = map::read(&b).unwrap();
            *LIVE.lock().unwrap() = Some((raw, map::apply(&raw, &settings::get())));
            repaint();
            sleep(Duration::from_millis(7));
        }
    }
    let set = |s: u32| {
        if STATE.swap(s, Relaxed) != s {
            changed();
            repaint();
        }
    };
    // Kısa kopmalarda oyun kolu kaybetmesin diye sanal kol takılı kalır.
    let mut target: Option<Target> = None;
    loop {
        if target.is_none() {
            match plug() {
                Ok(t) => target = Some(t),
                Err(e) => {
                    set(if matches!(e, vigem_client::Error::BusNotFound) { NO_BUS } else { BUS_ERROR });
                    sleep(Duration::from_secs(2));
                    continue;
                }
            }
        }
        let Some(dev) = hid::find() else {
            set(WAITING);
            sleep(Duration::from_secs(1));
            continue;
        };
        set(if dev.exclusive { CONNECTED } else { CONNECTED_SHARED });
        if matches!(HIDE.load(Relaxed), H_ACTIVE | H_RECONNECT) {
            hidhide::set_hide(if dev.exclusive || !dev.fresh { H_ACTIVE } else { H_RECONNECT });
        }
        let mut buf = [0u8; map::REPORT_LEN];
        let mut bus_ok = true;
        while let Some(n) = dev.read(&mut buf) {
            let Some(raw) = map::read(&buf[..n]) else { continue };
            let pad = map::apply(&raw, &settings::get());
            if target.as_mut().unwrap().update(&gamepad(pad)).is_err() {
                bus_ok = false;
                break;
            }
            *LIVE.lock().unwrap() = Some((raw, pad));
            repaint();
        }
        // Bağlantı koptu: basılı kalan tuş olmasın.
        *LIVE.lock().unwrap() = None;
        if !bus_ok || target.as_mut().unwrap().update(&XGamepad::default()).is_err() {
            target = None;
        }
        drop(dev);
        set(WAITING);
        sleep(Duration::from_millis(500));
    }
}

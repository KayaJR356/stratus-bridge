//! Kolu okuyup sanal Xbox koluna aktaran iş parçacığı.
use crate::shared::*;
use crate::chord::Chords;
use crate::{hid, hidhide, map, settings};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::{Relaxed, SeqCst}};
use std::{thread::sleep, time::Duration};
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};

use windows_sys::Win32::System::Threading::{GetCurrentThreadId, OpenThread, THREAD_TERMINATE};
use windows_sys::Win32::System::IO::CancelSynchronousIo;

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

/// Kol açıkken okuyan iş parçacığının numarası; 0 ise kol açık değil
static THREAD: AtomicU32 = AtomicU32::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

/// Kolu bırakır ve sanal kolu çıkarır. Bekleyen okuma iptal edilir; en çok 1 saniye sürer.
pub fn stop() {
    STOP.store(true, SeqCst);
    let id = THREAD.load(SeqCst);
    if id == 0 {
        return;
    }
    unsafe {
        let h = OpenThread(THREAD_TERMINATE, 0, id);
        for _ in 0..50 {
            if THREAD.load(SeqCst) == 0 {
                break;
            }
            if !h.is_null() {
                CancelSynchronousIo(h);
            }
            sleep(Duration::from_millis(20));
        }
    }
}

pub fn run(changed: impl Fn()) {
    // Yalnızca geliştirme: kol ve sürücü olmadan gerçek hızda sahte veri
    #[cfg(feature = "selftest")]
    if std::env::args().any(|a| a == "--sahte-kol") {
        if let Some(s) = std::env::var("STRATUS_KOP").ok().and_then(|s| s.parse().ok()) {
            for st in [WAITING, CONNECTED].into_iter().cycle() {
                STATE.store(st, Relaxed);
                changed();
                sleep(Duration::from_secs(s));
            }
        }
        STATE.store(CONNECTED, Relaxed);
        changed();
        for i in 0u32.. {
            let t = i as f32 * 0.05;
            let b = [0xC4, (128.0 + 120.0 * t.cos()) as u8, (127.0 + 120.0 * t.sin()) as u8, 128, 127, i as u8, 0, 1 << (i / 60 % 2), 0, 0, 0];
            // Kaymış analog denemesi: 2 saniyede bir it ve farklı yerlere bırak
            let b = if std::env::var_os("STRATUS_KAYMA").is_some() {
                let (n, ph) = (i / 285, i % 285);
                let (x, y) = if ph < 70 { (255, 127) } else { (138 + (n % 3 * 4) as u8, 120) };
                [0xC4, x, y, if ph < 70 { 0 } else { 128 }, 127, 0, 0, 0, 0, 0, 0]
            } else {
                b
            };
            let s = settings::get();
            let raw = map::read(&b, &s.center).unwrap();
            *LIVE.lock().unwrap() = Some((raw, map::apply(&raw, s.profile(profile_index()))));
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
    while !STOP.load(SeqCst) {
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
        THREAD.store(unsafe { GetCurrentThreadId() }, SeqCst);
        let Some(dev) = hid::find() else {
            THREAD.store(0, SeqCst);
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
        let mut chords = Chords::default();
        while let Some(n) = dev.read(&mut buf).filter(|_| !STOP.load(SeqCst)) {
            let mut tap = None;
            let (raw, pad) = {
                let s = settings::CURRENT.lock().unwrap();
                let Some(mut raw) = map::read(&buf[..n], &s.center) else { continue };
                if s.shortcuts {
                    let o = chords.feed(raw.pressed);
                    o.actions.into_iter().for_each(crate::win::press);
                    if o.tap {
                        let mut r = raw;
                        r.pressed = o.pressed | 1 << 8;
                        tap = Some(map::apply(&r, s.profile(profile_index())));
                    }
                    raw.pressed = o.pressed;
                }
                (raw, map::apply(&raw, s.profile(profile_index())))
            };
            if let Some(t) = tap {
                // Home'un oyuna kısa bir basış olarak gitmesi için
                let _ = target.as_mut().unwrap().update(&gamepad(t));
                sleep(Duration::from_millis(60));
            }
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
        THREAD.store(0, SeqCst);
        if STOP.load(SeqCst) {
            return;
        }
        set(WAITING);
        sleep(Duration::from_millis(500));
    }
}

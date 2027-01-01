//! Öndeki oyunu ve kolun pilini izler.
use crate::i18n::{pct, tr, trf};
use crate::chord::{Link, Note, ProfileNote};
use crate::shared::*;
use crate::{hidhide, settings, tray};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;
use std::{mem, time::Duration};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::Properties::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Çalışan süreçlerin exe adları. Süreç açılmadığı için hile korumalı oyunlarda da çalışır.
fn names() -> BTreeMap<u32, String> {
    let mut out = BTreeMap::new();
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if h == INVALID_HANDLE_VALUE {
            return out;
        }
        let mut e: PROCESSENTRY32W = mem::zeroed();
        e.dwSize = mem::size_of_val(&e) as u32;
        let mut ok = Process32FirstW(h, &mut e);
        while ok != 0 {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            out.insert(e.th32ProcessID, String::from_utf16_lossy(&e.szExeFile[..n]).to_lowercase());
            ok = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
    }
    out
}

/// Açık pencereler: (exe, pencere başlığı)
pub fn windows() -> Vec<(String, String)> {
    unsafe extern "system" fn each(h: HWND, lp: LPARAM) -> BOOL {
        let list = &mut *(lp as *mut Vec<(u32, String)>);
        let mut t = [0u16; 256];
        let n = GetWindowTextW(h, t.as_mut_ptr(), t.len() as i32);
        if n > 0 && IsWindowVisible(h) != 0 && GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0 {
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            list.push((pid, String::from_utf16_lossy(&t[..n as usize])));
        }
        1
    }
    let mut list: Vec<(u32, String)> = vec![];
    unsafe { EnumWindows(Some(each), &mut list as *mut _ as LPARAM) };
    let names = names();
    let mut out: Vec<(String, String)> = vec![];
    for (pid, title) in list {
        let Some(exe) = names.get(&pid) else { continue };
        let skip = pid == std::process::id() || ["explorer.exe", "applicationframehost.exe", "textinputhost.exe"].contains(&exe.as_str());
        if !skip && !out.iter().any(|o| o.0 == *exe) {
            out.push((exe.clone(), title));
        }
    }
    out
}

/// Windows'un Bluetooth ayarlarında gösterdiği pil yüzdesi. Kolun HID aygıtından
/// üst aygıtlara doğru aranır.
fn battery() -> Option<u32> {
    if cfg!(feature = "selftest") {
        if let Ok(v) = std::env::var("STRATUS_PIL") {
            return v.parse().ok();
        }
    }
    const KEY: DEVPROPKEY = DEVPROPKEY { fmtid: GUID { data1: 0x104EA319, data2: 0x6EE2, data3: 0x4701, data4: [0xBD, 0x47, 0x8D, 0xDB, 0xF4, 0x25, 0xBB, 0xE5] }, pid: 2 };
    let id = crate::win::w(&hidhide::device()?);
    unsafe {
        let mut node = 0u32;
        if CM_Locate_DevNodeW(&mut node, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
            return None;
        }
        for _ in 0..4 {
            let (mut ty, mut v, mut n) = (0, 0u8, 1u32);
            if CM_Get_DevNode_PropertyW(node, &KEY, &mut ty, &mut v, &mut n, 0) == CR_SUCCESS && ty == DEVPROP_TYPE_BYTE && v <= 100 {
                return Some(v as u32);
            }
            let mut up = 0;
            if CM_Get_Parent(&mut up, node, 0) != CR_SUCCESS {
                return None;
            }
            node = up;
        }
    }
    None
}

/// Öndeki programa göre kullanılacak profil
fn front() -> (bool, usize) {
    let mut pid = 0;
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || GetWindowThreadProcessId(h, &mut pid) == 0 {
            return (false, 0);
        }
    }
    // Pencere kapalıyken Windows tepsi kısmını önde sayabilir; o sayılmaz
    if pid == std::process::id() && CTX.lock().unwrap().is_some() {
        return (true, ACTIVE.load(Relaxed));
    }
    let s = settings::CURRENT.lock().unwrap();
    if s.profiles.len() < 2 {
        return (false, 0);
    }
    drop(s);
    let exe = names().remove(&pid).unwrap_or_default();
    (false, settings::CURRENT.lock().unwrap().find(&exe))
}

pub fn start() {
    std::thread::spawn(|| {
        let mut wait = 0;
        let mut warned = false;
        let mut link = Link::default();
        let mut profile = ProfileNote::default();
        loop {
            let (own, p) = front();
            let changed = OWN_FRONT.swap(own, Relaxed) != own;
            if ACTIVE.swap(p, Relaxed) != p || changed {
                repaint();
            }
            if !matches!(state(), CONNECTED | CONNECTED_SHARED) {
                wait = 0;
                if BATTERY.swap(UNKNOWN, Relaxed) != UNKNOWN {
                    tray::refresh();
                }
            } else if wait == 0 {
                // Bağlantıdan hemen sonra bilgi gecikebilir; öğrenene kadar sık bak
                let b = battery();
                wait = if b.is_some() { 60 } else { 10 };
                let v = b.unwrap_or(UNKNOWN);
                if BATTERY.swap(v, Relaxed) != v {
                    tray::refresh();
                    repaint();
                }
                match b {
                    Some(v) if v <= 15 && !warned => {
                        warned = true;
                        tray::note(trf("Kolun pili {}", &[&pct(v)]), tr("Kolu yakında şarj et."));
                    }
                    Some(v) if v >= 25 => warned = false,
                    _ => {}
                }
            } else {
                wait -= 1;
            }
            let connected = matches!(state(), CONNECTED | CONNECTED_SHARED);
            if !own && connected && profile.tick(p) {
                let s = settings::CURRENT.lock().unwrap();
                if s.notify {
                    tray::note(trf("{} profili etkin", &[&s.profile(p).name]), tr("Tuşlar ve ayarlar bu oyuna göre değişti."));
                }
            }
            let note = link.tick(matches!(state(), CONNECTED | CONNECTED_SHARED), crate::shared::battery());
            // Pencere öndeyken durum zaten ekranda
            if let Some(n) = note.filter(|_| !own && settings::CURRENT.lock().unwrap().notify) {
                match n {
                    // Düşük pil uyarısının üstüne yazma
                    Note::Connected(Some(v)) if v <= 15 => {}
                    Note::Connected(v) => tray::note(trf("Kol bağlandı{}", &[&v.map_or(String::new(), |v| trf(", pil {}", &[&pct(v)]))]), tr("Kullanıma hazır.")),
                    Note::Lost(v) => tray::note(tr("Kolun bağlantısı koptu").into(), &trf("Kol kapandı veya uzaklaştı.{}", &[&v.map_or(String::new(), |v| trf(" Son pil {}.", &[&pct(v)]))])),
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

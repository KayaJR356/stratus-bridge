//! Küçük Windows yardımcıları: başlangıçta çalışma, kabuk bağlantıları.
use crate::chord::Action;
use std::ptr;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn message(text: &str) {
    unsafe { MessageBoxW(ptr::null_mut(), w(text).as_ptr(), w("Stratus Bridge").as_ptr(), MB_OK | MB_ICONINFORMATION) };
}

pub fn open_bluetooth() {
    unsafe { ShellExecuteW(ptr::null_mut(), w("open").as_ptr(), w("ms-settings:bluetooth").as_ptr(), ptr::null(), ptr::null(), SW_SHOWNORMAL) };
}

/// Home kısayollarının klavye karşılığını gönderir
pub fn press(a: Action) {
    let (keys, n): (&[u16], usize) = match a {
        Action::VolumeUp => (&[VK_VOLUME_UP], 2),
        Action::VolumeDown => (&[VK_VOLUME_DOWN], 2),
        Action::Mute => (&[VK_VOLUME_MUTE], 1),
        Action::PlayPause => (&[VK_MEDIA_PLAY_PAUSE], 1),
        Action::Screenshot => (&[VK_LWIN, VK_SNAPSHOT], 1),
    };
    let key = |vk: u16, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: KEYEVENTF_EXTENDEDKEY | if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: 0 },
        },
    };
    let mut v = vec![];
    for _ in 0..n {
        v.extend(keys.iter().map(|k| key(*k, false)));
        v.extend(keys.iter().rev().map(|k| key(*k, true)));
    }
    unsafe { SendInput(v.len() as u32, v.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "StratusBridge";

pub fn autostart() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w(NAME).as_ptr(), RRF_RT_REG_SZ, ptr::null_mut(), ptr::null_mut(), ptr::null_mut()) == 0 }
}

pub fn set_autostart(on: bool) -> bool {
    unsafe {
        if !on {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w(NAME).as_ptr()) == 0;
        }
        let Ok(exe) = std::env::current_exe() else { return false };
        let v = w(&format!("\"{}\" --tepsi", exe.display()));
        RegSetKeyValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w(NAME).as_ptr(), REG_SZ, v.as_ptr() as *const _, v.len() as u32 * 2) == 0
    }
}

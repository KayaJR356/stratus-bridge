//! Küçük Windows yardımcıları: başlangıçta çalışma, kabuk bağlantıları.
use std::ptr;
use windows_sys::Win32::System::Registry::*;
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

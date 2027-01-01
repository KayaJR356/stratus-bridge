//! Tek kopya çalışma ve güvenilir kapanış.
use crate::update;
use crate::win::w;
use crate::{hidhide, tray, worker};
use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};
use std::{mem, path::PathBuf, ptr, thread::sleep, time::Duration};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::System::Threading::*;

static MUTEX: AtomicIsize = AtomicIsize::new(0);

fn try_lock() -> bool {
    unsafe {
        let m = CreateMutexW(ptr::null(), 0, w("Local\\StratusBridge").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(m);
            return false;
        }
        MUTEX.store(m as isize, SeqCst);
        true
    }
}

/// Bu kopya çalışmalı mı? `updated`: güncelleme sonrası açılış.
/// Çalışan sağlam bir kopya varsa onun penceresini açar ve false döner;
/// takılı kalmış bir kopya varsa onu kapatıp yerine geçer.
pub fn acquire(updated: bool) -> bool {
    for _ in 0..25 {
        if try_lock() {
            return true;
        }
        // Açılmakta olan kopyanın penceresi birazdan oluşur; kapanan kopya birazdan çıkar
        if !updated && tray::show_other() {
            return false;
        }
        sleep(Duration::from_millis(200));
    }
    kill_others();
    for _ in 0..10 {
        if try_lock() {
            break;
        }
        sleep(Duration::from_millis(200));
    }
    true
}

/// Yalnızca bu programın kendi kopyalarını kapatır: adı ve klasörü uymalı.
fn kill_others() {
    let Some(exe) = std::env::current_exe().ok() else { return };
    let (Some(name), Some(dir)) = (exe.file_name().map(|n| n.to_string_lossy().to_lowercase()), exe.parent()) else { return };
    let dirs: Vec<String> = [Some(dir.to_path_buf()), update::store()].into_iter().flatten().map(|d| d.to_string_lossy().to_lowercase()).collect();
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if s == INVALID_HANDLE_VALUE {
            return;
        }
        let mut e: PROCESSENTRY32W = mem::zeroed();
        e.dwSize = mem::size_of_val(&e) as u32;
        let mut ok = Process32FirstW(s, &mut e);
        while ok != 0 {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            let pname = String::from_utf16_lossy(&e.szExeFile[..n]).to_lowercase();
            if e.th32ProcessID != GetCurrentProcessId() && (pname == name || pname.ends_with(".eski.exe") || pname.starts_with("eski")) {
                let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, e.th32ProcessID);
                if !h.is_null() {
                    let mut b = [0u16; 2048];
                    let mut len = b.len() as u32;
                    let found = QueryFullProcessImageNameW(h, 0, b.as_mut_ptr(), &mut len) != 0;
                    let parent = PathBuf::from(String::from_utf16_lossy(&b[..len as usize])).parent().map(|p| p.to_string_lossy().to_lowercase());
                    if found && parent.is_some_and(|p| dirs.contains(&p)) {
                        TerminateProcess(h, 0);
                        WaitForSingleObject(h, 3000);
                    }
                    CloseHandle(h);
                }
            }
            ok = Process32NextW(s, &mut e);
        }
        CloseHandle(s);
    }
}

/// Programı kapatır. Olağan süreç çıkışı ekran kartı ve kol sürücülerinin
/// temizliğini bekler ve takılabilir; bu yüzden önce kolu bırakır, sonra süreci
/// doğrudan sonlandırır.
pub fn exit() -> ! {
    #[cfg(feature = "selftest")]
    if std::env::var_os("STRATUS_TAKIL").is_some() {
        loop {
            sleep(Duration::from_secs(60));
        }
    }
    // Aşağıdaki adımlardan biri takılırsa yine de kapan
    std::thread::spawn(|| {
        sleep(Duration::from_secs(3));
        unsafe { TerminateProcess(GetCurrentProcess(), 0) };
    });
    worker::stop();
    hidhide::release();
    unsafe {
        // Yeni kopya, bu süreç tamamen silinmeden de başlayabilsin
        CloseHandle(MUTEX.swap(0, SeqCst) as HANDLE);
        TerminateProcess(GetCurrentProcess(), 0);
    }
    loop {
        sleep(Duration::from_secs(1));
    }
}

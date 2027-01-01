//! Sistem tepsisi simgesi. Kendi iş parçacığında çalışır.
use crate::shared::{battery, status, CTX};
use crate::win::w;
use crate::worker;
use eframe::egui::ViewportCommand;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed};
use std::sync::{mpsc::{Receiver, Sender}, Mutex};
use std::{mem, ptr};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const WM_TRAY: u32 = WM_APP + 1;
const WM_STATE: u32 = WM_APP + 2;
const WM_SHOW: u32 = WM_APP + 3;
const WM_CLOSED: u32 = WM_APP + 4;
const WM_LOW: u32 = WM_APP + 5;
const CLASS: &str = "StratusBridgeTray";
static TASKBAR: AtomicU32 = AtomicU32::new(0);
static HWND_: AtomicIsize = AtomicIsize::new(0);
static OPEN: Mutex<Option<Sender<()>>> = Mutex::new(None);
static MAIN: AtomicU32 = AtomicU32::new(0);

fn battery_text() -> String {
    battery().map_or(String::new(), |b| format!(", pil %{b}"))
}

unsafe fn icon(rgb: [u8; 3]) -> HICON {
    let glyph = include_bytes!("../res/glyph32.a");
    let mut px: Vec<u8> = glyph.iter().flat_map(|a| [rgb[2], rgb[1], rgb[0], *a]).collect();
    // Alt kenarda pil çubuğu; azalınca kırmızı
    if let Some(b) = battery() {
        let on = if b <= 15 { [0x5A, 0x64, 0xE8, 0xFF] } else { [0xFF; 4] };
        for y in 28..32 {
            for x in 2..30 {
                let c = if (x - 2) * 100 < b as usize * 28 { on } else { [0x80, 0x80, 0x80, 0x90] };
                px[(y * 32 + x) * 4..][..4].copy_from_slice(&c);
            }
        }
    }
    let mask = [0u8; 32 * 4];
    CreateIcon(GetModuleHandleW(ptr::null()), 32, 32, 1, 32, mask.as_ptr(), px.as_ptr())
}

unsafe fn notify(hwnd: HWND, op: u32) {
    let (text, rgb) = status();
    let mut d: NOTIFYICONDATAW = mem::zeroed();
    d.cbSize = mem::size_of_val(&d) as u32;
    d.hWnd = hwnd;
    d.uID = 1;
    if op != NIM_DELETE {
        d.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
        d.uCallbackMessage = WM_TRAY;
        d.hIcon = icon(rgb);
        for (a, b) in d.szTip[..127].iter_mut().zip(format!("Stratus Bridge: {text}{}", battery_text()).encode_utf16()) {
            *a = b;
        }
    }
    Shell_NotifyIconW(op, &d);
    if !d.hIcon.is_null() {
        DestroyIcon(d.hIcon);
    }
}

/// Pencere açıksa öne getirir, kapalıysa ana iş parçacığına açtırır.
fn show() {
    if let Some(c) = &*CTX.lock().unwrap() {
        c.send_viewport_cmd(ViewportCommand::Minimized(false));
        c.send_viewport_cmd(ViewportCommand::Focus);
        c.request_repaint();
    } else if let Some(tx) = &*OPEN.lock().unwrap() {
        let _ = tx.send(());
        // Ana iş parçacığı mesaj bekliyor; uyandır
        unsafe { PostThreadMessageW(MAIN.load(Relaxed), WM_NULL, 0, 0) };
    }
}

unsafe fn menu(hwnd: HWND) {
    let m = CreatePopupMenu();
    AppendMenuW(m, MF_STRING | MF_GRAYED, 0, w(&format!("{}{}", status().0, battery_text())).as_ptr());
    AppendMenuW(m, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(m, MF_STRING, 1, w("Pencereyi aç").as_ptr());
    AppendMenuW(m, MF_STRING, 2, w("Çıkış").as_ptr());
    SetMenuDefaultItem(m, 1, 0);
    let mut p: POINT = mem::zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, ptr::null());
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(m);
    match id {
        1 => show(),
        2 => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY if lp as u32 == WM_RBUTTONUP => menu(hwnd),
        WM_TRAY if lp as u32 == WM_LBUTTONUP => show(),
        WM_SHOW => show(),
        WM_ENDSESSION if wp != 0 => crate::hidhide::release(),
        WM_CLOSED => closed_note(hwnd),
        WM_LOW => balloon(hwnd, &format!("Kolun pili %{}", battery().unwrap_or(0)), "Kolu yakında şarj et."),
        WM_STATE => notify(hwnd, NIM_MODIFY),
        WM_DESTROY => {
            notify(hwnd, NIM_DELETE);
            crate::hidhide::release();
            // Sanal kol, süreç kapanınca sürücü tarafından çıkarılır.
            std::process::exit(0);
        }
        m if m != 0 && m == TASKBAR.load(Relaxed) => notify(hwnd, NIM_ADD),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

/// Zaten çalışan bir kopya varsa onun penceresini açar ve false döner.
/// `updated`: güncelleme sonrası açılış; önceki kopyanın kapanmasını bekler.
pub fn single_instance(updated: bool) -> bool {
    unsafe {
        for _ in 0..if updated { 75 } else { 1 } {
            let m = CreateMutexW(ptr::null(), 0, w("Local\\StratusBridge").as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return true;
            }
            CloseHandle(m);
            if updated {
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }
        let h = FindWindowW(w(CLASS).as_ptr(), ptr::null());
        if h.is_null() {
            crate::win::message("Stratus Bridge'in eski sürümü açık. Saatin yanındaki simgesinden kapatıp tekrar dene.");
        } else {
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            AllowSetForegroundWindow(pid);
            PostMessageW(h, WM_SHOW, 0, 0);
        }
        false
    }
}

/// Pencere kapanınca programın sürdüğünü bir kez bildirir.
unsafe fn closed_note(hwnd: HWND) {
    static SHOWN: AtomicBool = AtomicBool::new(false);
    if !SHOWN.swap(true, Relaxed) {
        balloon(hwnd, "Kol çalışmaya devam ediyor", "Pencereyi açmak veya çıkmak için saatin yanındaki kol simgesini kullan.");
    }
}

unsafe fn balloon(hwnd: HWND, title: &str, text: &str) {
    let mut d: NOTIFYICONDATAW = mem::zeroed();
    d.cbSize = mem::size_of_val(&d) as u32;
    d.hWnd = hwnd;
    d.uID = 1;
    d.uFlags = NIF_INFO;
    d.dwInfoFlags = NIIF_NONE;
    for (a, b) in d.szInfoTitle[..63].iter_mut().zip(title.encode_utf16()) {
        *a = b;
    }
    for (a, b) in d.szInfo[..255].iter_mut().zip(text.encode_utf16()) {
        *a = b;
    }
    Shell_NotifyIconW(NIM_MODIFY, &d);
}

fn post(msg: u32) {
    unsafe { PostMessageW(HWND_.load(Relaxed) as HWND, msg, 0, 0) };
}
/// Simgeyi ve ipucunu yeniler
pub fn refresh() {
    post(WM_STATE);
}
pub fn low_battery() {
    post(WM_LOW);
}
pub fn closed() {
    unsafe { PostMessageW(HWND_.load(Relaxed) as HWND, WM_CLOSED, 0, 0) };
}

/// Ana iş parçacığını mesaj kuyruğuyla hazırlar; `start`'tan önce çağrılır.
pub fn prepare_main() {
    unsafe {
        let mut msg: MSG = mem::zeroed();
        PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_NOREMOVE);
        MAIN.store(GetCurrentThreadId(), Relaxed);
    }
}

/// Pencere istenene kadar bekler. Beklerken mesajları işler: kapanan pencerenin
/// silinmesi bu iş parçacığına mesajla bildirilir, işlenmezse pencere ekranda donar.
pub fn wait_open(rx: &Receiver<()>) {
    unsafe {
        let mut msg: MSG = mem::zeroed();
        while rx.try_recv().is_err() {
            if GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

pub fn quit() {
    unsafe { PostMessageW(HWND_.load(Relaxed) as HWND, WM_CLOSE, 0, 0) };
}

pub fn start(open: Sender<()>) {
    *OPEN.lock().unwrap() = Some(open);
    std::thread::spawn(|| unsafe {
        let class = w(CLASS);
        let inst = GetModuleHandleW(ptr::null());
        let mut wc: WNDCLASSW = mem::zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        TASKBAR.store(RegisterWindowMessageW(w("TaskbarCreated").as_ptr()), Relaxed);
        let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), inst, ptr::null());
        HWND_.store(hwnd as isize, Relaxed);
        notify(hwnd, NIM_ADD);
        let h = hwnd as isize;
        std::thread::spawn(move || {
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            worker::run(move || {
                PostMessageW(h as HWND, WM_STATE, 0, 0);
            });
        });
        let mut msg: MSG = mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

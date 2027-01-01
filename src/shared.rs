//! İş parçacıkları arasında paylaşılan durum.
use crate::i18n::tr;
use crate::map::{Pad, Raw};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

pub const STARTING: u32 = 0;
pub const WAITING: u32 = 1;
pub const CONNECTED: u32 = 2;
/// Bağlı, ama gerçek kol diğer programlara kapatılamadı
pub const CONNECTED_SHARED: u32 = 3;
pub const NO_BUS: u32 = 4;
pub const BUS_ERROR: u32 = 5;
pub static STATE: AtomicU32 = AtomicU32::new(STARTING);

pub fn state() -> u32 {
    STATE.load(Relaxed)
}

/// Öndeki oyunun profili
pub static ACTIVE: AtomicUsize = AtomicUsize::new(0);
/// Pencerede düzenlenen profil
pub static EDIT: AtomicUsize = AtomicUsize::new(0);
/// Kendi penceremiz önde mi?
pub static OWN_FRONT: AtomicBool = AtomicBool::new(false);

/// Kendi penceremiz öndeyken düzenlenen profil denenir, yoksa oyununki kullanılır.
pub fn profile_index() -> usize {
    if OWN_FRONT.load(Relaxed) { EDIT.load(Relaxed) } else { ACTIVE.load(Relaxed) }
}

pub const UNKNOWN: u32 = 255;
/// Pil yüzdesi veya UNKNOWN
pub static BATTERY: AtomicU32 = AtomicU32::new(UNKNOWN);
pub fn battery() -> Option<u32> {
    Some(BATTERY.load(Relaxed)).filter(|b| *b <= 100)
}

pub static LIVE: Mutex<Option<(Raw, Pad)>> = Mutex::new(None);

#[derive(Clone, Debug, PartialEq)]
pub enum Install {
    Idle,
    /// 0..1
    Downloading(f32),
    Running,
    Reboot,
    Done,
    Failed(String),
}
/// Kurulabilen sürücüler (INSTALL sırası)
pub const VIGEM: usize = 0;
pub const HIDHIDE: usize = 1;
pub static INSTALL: Mutex<[Install; 2]> = Mutex::new([Install::Idle, Install::Idle]);

#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    Idle,
    Checking,
    Latest,
    Downloading(f32),
    /// Yeni sürüm yerinde, yeniden başlatma bekliyor
    Ready(String),
    Failed(String),
}
pub static UPDATE: Mutex<Update> = Mutex::new(Update::Idle);

pub fn set_update(u: Update) {
    *UPDATE.lock().unwrap() = u;
    repaint();
}

/// HidHide durumu
pub const H_NONE: u32 = 0;
pub const H_OFF: u32 = 1;
pub const H_WAIT: u32 = 2;
/// Gizlendi, ama kolu önceden açmış programlar kol yeniden bağlanana kadar görür
pub const H_RECONNECT: u32 = 3;
pub const H_ACTIVE: u32 = 4;
pub const H_BUSY: u32 = 5;
pub static HIDE: AtomicU32 = AtomicU32::new(H_NONE);

/// Açık pencere varsa yenilemek ve öne getirmek için
pub static CTX: Mutex<Option<eframe::egui::Context>> = Mutex::new(None);

/// true iken pencere zaten kendi kendine yenileniyordur. Kol verisi pencereden hızlı
/// gelir; her veri için istek gönderilirse tıklamalar sırada bekler.
pub static PENDING: AtomicBool = AtomicBool::new(false);

pub fn repaint() {
    if PENDING.swap(true, Relaxed) {
        return;
    }
    if let Some(c) = &*CTX.lock().unwrap() {
        c.request_repaint();
    }
}

pub fn set_install(which: usize, i: Install) {
    INSTALL.lock().unwrap()[which] = i;
    repaint();
}

/// Hata metinleri oluştuğu dilde saklanır; dil değişince eski dilde kalmasınlar.
pub fn drop_errors() {
    for i in INSTALL.lock().unwrap().iter_mut().filter(|i| matches!(i, Install::Failed(_))) {
        *i = Install::Idle;
    }
    let mut u = UPDATE.lock().unwrap();
    if matches!(*u, Update::Failed(_)) {
        *u = Update::Idle;
    }
}

pub fn status() -> (&'static str, [u8; 3]) {
    match state() {
        CONNECTED | CONNECTED_SHARED => (tr("Kol bağlı"), [0x3F, 0xC2, 0x82]),
        WAITING => (tr("Kol bekleniyor"), [0xE5, 0xAE, 0x45]),
        NO_BUS => (tr("Sürücü gerekli"), [0xE8, 0x64, 0x5A]),
        BUS_ERROR => (tr("Sürücü yanıt vermiyor"), [0xE8, 0x64, 0x5A]),
        _ => (tr("Başlatılıyor"), [0x8A, 0x93, 0x9C]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn errors_dropped_on_language_change() {
        *INSTALL.lock().unwrap() = [Install::Failed("x".into()), Install::Reboot];
        *UPDATE.lock().unwrap() = Update::Failed("x".into());
        drop_errors();
        assert_eq!(*INSTALL.lock().unwrap(), [Install::Idle, Install::Reboot]);
        assert_eq!(*UPDATE.lock().unwrap(), Update::Idle);
        *UPDATE.lock().unwrap() = Update::Ready("1.0.0".into());
        drop_errors();
        assert_eq!(*UPDATE.lock().unwrap(), Update::Ready("1.0.0".into()));
    }
}

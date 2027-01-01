//! Arayüz dili. Metinler kaynakta Türkçe yazılır, İngilizcesi buradaki tablodan gelir.
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ENGLISH: AtomicBool = AtomicBool::new(false);
pub const AUTO: u8 = 0;
pub const TR: u8 = 1;
pub const NAMES: [&str; 2] = ["Türkçe", "English"];

pub fn set(lang: u8) {
    ENGLISH.store(if lang == AUTO { !system_turkish() } else { lang != TR }, Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Relaxed)
}

/// Windows'un görüntü dili Türkçe mi?
#[cfg(windows)]
fn system_turkish() -> bool {
    unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() & 0x3FF == 0x1F }
}
#[cfg(not(windows))]
fn system_turkish() -> bool {
    std::env::var("LANG").map_or(true, |l| !l.starts_with("en"))
}

pub fn tr(s: &'static str) -> &'static str {
    if !english() {
        return s;
    }
    TABLE.iter().find(|t| t.0 == s).map_or(s, |t| t.1)
}

/// `{}` yerlerini sırayla doldurur.
pub fn trf(s: &'static str, args: &[&dyn Display]) -> String {
    let mut parts = tr(s).split("{}");
    let mut out = parts.next().unwrap_or("").to_string();
    for (i, p) in parts.enumerate() {
        out += &args.get(i).map_or(String::new(), |a| a.to_string());
        out += p;
    }
    out
}

/// Türkçede %80, İngilizcede 80%
pub fn pct(v: u32) -> String {
    if english() { format!("{v}%") } else { format!("%{v}") }
}

#[rustfmt::skip]
const TABLE: &[(&str, &str)] = &[
    ("Kol", "Controller"),
    ("Tuşlar", "Buttons"),
    ("Analog ve tetik", "Sticks & triggers"),
    ("Ayarlar", "Settings"),
    ("Ayarlar kaydedilemedi.", "Settings could not be saved."),
    ("Sürücü indiriliyor", "Downloading the driver"),
    ("Kurulum açıldı", "Installer opened"),
    ("Windows izin isterse onayla ve kurulum penceresindeki adımları tamamla.", "If Windows asks for permission, approve it, then finish the steps in the installer window."),
    ("Sürücü kuruldu", "Driver installed"),
    ("Kolu kullanmak için bilgisayarı yeniden başlat.", "Restart your PC to use the controller."),
    ("Kolun çalışması için bir sürücü gerekiyor", "The controller needs a driver to work"),
    ("Sürücü yanıt vermiyor", "Driver not responding"),
    ("ViGEmBus 1.22.0, 6 MB. Geliştiricinin GitHub sayfasından indirilir.", "ViGEmBus 1.22.0, 6 MB. Downloaded from the developer's GitHub page."),
    ("Tekrar dene", "Try again"),
    ("İndir ve kur", "Download and install"),
    ("Kolu aç. İlk kez bağlıyorsan Bluetooth ayarlarından \"SteelSeries Stratus+\" cihazını ekle.", "Turn on the controller. First time? Add \"SteelSeries Stratus+\" in Bluetooth settings."),
    ("Bluetooth ayarları", "Bluetooth settings"),
    ("Koldaki tuşun oyunda ne yapacağını seç. Bastığın tuş burada renklenir.", "Choose what each button does in games. Pressed buttons light up here."),
    ("Varsayılana dön", "Reset to default"),
    ("Sol analog", "Left stick"),
    ("Sağ analog", "Right stick"),
    ("Tetikler", "Triggers"),
    ("Başlangıç noktası", "Starts at"),
    ("Tam basılı sayılma noktası", "Fully pressed at"),
    ("Bu profili varsayılana döndür", "Reset this profile to default"),
    ("Profil", "Profile"),
    ("Genel", "General"),
    ("Oyun ekle", "Add game"),
    ("Açık programlar", "Open programs"),
    ("Oyunu göremiyorsan önce oyunu aç, sonra buraya dön.", "Don't see your game? Start it, then come back here."),
    ("Silmek için tekrar bas", "Press again to delete"),
    ("Sil", "Delete"),
    ("Kendi profili olmayan bütün oyunlarda kullanılır.", "Used for every game without its own profile."),
    ("Ad", "Name"),
    ("Analog kalibrasyonu", "Stick calibration"),
    ("Analog dokunmadan kayıyorsa merkezini yeniden ölçer. Bütün profillerde geçerlidir.", "Re-measures the center if a stick drifts on its own. Applies to all profiles."),
    ("Vazgeç", "Cancel"),
    ("Uygula", "Apply"),
    ("Kapat", "Close"),
    ("Kalibre et", "Calibrate"),
    ("Önce kolu bağla", "Connect the controller first"),
    ("Sıfırla", "Reset"),
    ("Windows ile başlat", "Start with Windows"),
    ("Pencere açılmadan, saatin yanında başlar.", "Starts next to the clock without opening a window."),
    ("Başlangıç ayarı değiştirilemedi.", "Could not change the startup setting."),
    ("Pencere kapanınca çalışmaya devam et", "Keep running when the window is closed"),
    ("Kapalıysa pencereyi kapatmak programı da kapatır ve kol oyunda çalışmaz.", "If off, closing the window quits the app and the controller stops working in games."),
    ("Bildirimler", "Notifications"),
    ("Kol bağlanınca, kopunca ve oyun profili devreye girince haber verir.", "Tells you when the controller connects or disconnects and when a game profile kicks in."),
    ("Home kısayolları", "Home shortcuts"),
    ("Home basılıyken: yukarı/aşağı ses, sol sessiz, sağ oynat/duraklat, X ekran görüntüsü.", "Hold Home and press: up/down for volume, left to mute, right to play/pause, X for a screenshot."),
    ("Sürücü (ViGEmBus)", "Driver (ViGEmBus)"),
    ("Kurulu değil", "Not installed"),
    ("Yanıt vermiyor", "Not responding"),
    ("Denetleniyor", "Checking"),
    ("Çalışıyor", "Running"),
    ("Windows bu kol için bilgi vermiyor", "Windows doesn't report it for this controller"),
    ("Kol bağlı değil", "Controller not connected"),
    ("Pil", "Battery"),
    ("Tamam", "OK"),
    ("Otomatik güncelle", "Update automatically"),
    ("Yeni sürüm arka planda iner; pencere ve kol kapalıyken kurulur.", "New versions download in the background and install while the window is closed and the controller is off."),
    ("En yeni sürümü kullanıyorsun", "You have the latest version"),
    ("Yeni sürüm indiriliyor", "Downloading the new version"),
    ("Yeni sürüm hazır", "New version ready"),
    ("GitHub'daki sürümle karşılaştırılır", "Compares with the version on GitHub"),
    ("Güncellemeleri denetle", "Check for updates"),
    ("Gerçek kolu diğer programlardan gizle", "Hide the real controller from other programs"),
    ("Steam ve oyunlar yalnızca Xbox kolunu görür, tuşlar çift algılanmaz.", "Steam and games only see the Xbox controller, so presses don't register twice."),
    ("HidHide indiriliyor", "Downloading HidHide"),
    ("Açık işlerini kaydet; kurulum bilgisayarı yeniden başlatmak isteyebilir.", "Save your work; the installer may ask to restart your PC."),
    ("HidHide kuruldu", "HidHide installed"),
    ("Gizlemenin başlaması için bilgisayarı yeniden başlat.", "Restart your PC to start hiding the controller."),
    ("HidHide 1.5.230 gerekir, 8 MB. Kurulumdan sonra bilgisayar yeniden başlatılır.", "Needs HidHide 1.5.230, 8 MB. Your PC must restart after installation."),
    ("Etkin", "Active"),
    ("Kolu bir kez kapatıp aç. Steam açıksa onu da yeniden başlat.", "Turn the controller off and on again. Restart Steam too if it's open."),
    ("HidHide yanıt vermedi. HidHide penceresi açıksa kapat, sonra kolu kapatıp aç.", "HidHide didn't respond. Close the HidHide window if it's open, then turn the controller off and on again."),
    ("Kol bağlanınca etkinleşir", "Activates when the controller connects"),
    ("Kol birkaç saniye kopar, sonra kendiliğinden bağlanır.", "The controller drops for a few seconds, then reconnects by itself."),
    ("Yeniden başlat", "Restart"),
    ("Ölü bölge", "Dead zone"),
    ("Tepki", "Response"),
    ("Dikey ekseni ters çevir", "Invert vertical axis"),
    ("Yukarı itince aşağı gider.", "Pushing up moves down."),
    ("Yukarı", "Up"),
    ("Aşağı", "Down"),
    ("Sol", "Left"),
    ("Sağ", "Right"),
    ("Xbox tuşu", "Xbox button"),
    ("LT (tam)", "LT (full)"),
    ("RT (tam)", "RT (full)"),
    ("Kapalı", "Off"),
    ("Doğrusal", "Linear"),
    ("Hassas", "Precise"),
    ("Hızlı", "Fast"),
    ("Kol bağlı", "Controller connected"),
    ("Kol bekleniyor", "Waiting for controller"),
    ("Sürücü gerekli", "Driver needed"),
    ("Başlatılıyor", "Starting"),
    ("Pencereyi aç", "Open window"),
    ("Çıkış", "Quit"),
    ("Kol çalışmaya devam ediyor", "The controller keeps working"),
    ("Pencereyi açmak veya çıkmak için saatin yanındaki kol simgesini kullan.", "Use the controller icon next to the clock to open the window or quit."),
    ("Kolu yakında şarj et.", "Charge it soon."),
    ("Tuşlar ve ayarlar bu oyuna göre değişti.", "Buttons and settings now match this game."),
    ("Kullanıma hazır.", "Ready to use."),
    ("Kolun bağlantısı koptu", "Controller disconnected"),
    ("İnen dosya doğrulanamadı, kurulum durduruldu. Tekrar dene.", "The downloaded file could not be verified, so setup stopped. Try again."),
    ("Kullanıcı klasörü bulunamadı.", "User folder not found."),
    ("Kaydedilen dosya doğrulanamadı, kurulum durduruldu.", "The saved file could not be verified, so setup stopped."),
    ("Yönetici izni verilmedi. Kurulum için izin gerekiyor.", "Administrator permission was not given. Setup needs it."),
    ("Kurulum tamamlanmadı.", "Setup was not completed."),
    ("Kurulum bitti ama sürücü görünmüyor. Kurulumu iptal ettiysen tekrar dene, tamamladıysan bilgisayarı yeniden başlat.", "Setup ended but the driver isn't there. If you cancelled, try again; if you finished, restart your PC."),
    ("Kurulum iptal edildi.", "Setup was cancelled."),
    ("İnen dosya beklenenden farklı, işlem durduruldu.", "The downloaded file isn't what was expected, so the download was stopped."),
    ("Sürüm bilgisi okunamadı.", "Could not read the version info."),
    ("Yeni sürümün dosyası henüz yüklenmemiş.", "The new version's file isn't uploaded yet."),
    ("Yeni sürümün doğrulama bilgisi yok.", "The new version has no verification info."),
    ("İnen güncelleme doğrulanamadı, kurulmadı.", "The downloaded update could not be verified and was not installed."),
    ("yeni sürüm bu bilgisayarda açılmadı", "the new version did not start on this PC"),
    ("Dil", "Language"),
    ("Otomatik", "Automatic"),
    ("Dosya kaydedilemedi: {}", "Could not save the file: {}"),
    ("Dosya açılamadı: {}", "Could not open the file: {}"),
    ("Kurulum başlatılamadı. (kod {})", "Could not start setup. (code {})"),
    ("Oyunların gördüğü durum. Kullanılan profil: {}", "What games see. Profile in use: {}"),
    ("{} öndeyken kendiliğinden kullanılır.", "Used automatically while {} is in front."),
    ("Her iki analogu {} kez sonuna kadar it ve bırak. Her bırakışta bir saniye bekle.", "Push each stick all the way and let go, {} times. Wait a second after each."),
    ("Sol {}     Sağ {}", "Left {}     Right {}"),
    ("Merkez ayarlandı. Önerilen ölü bölge: sol {}, sağ {}", "Center set. Suggested dead zone: left {}, right {}"),
    ("{} sürümüne güncellendi", "Updated to {}"),
    ("Sürüm {}", "Version {}"),
    ("Stratus Bridge {} hazır", "Stratus Bridge {} is ready"),
    ("Pencere açılamadı, ama kol çalışmaya devam ediyor.\n\n{}", "The window could not open, but the controller keeps working.\n\n{}"),
    (", pil {}", ", battery {}"),
    ("Yayınlanan dosya {} sürümü değil, kurulmadı.", "The published file is not version {}, so it was not installed."),
    ("Güncelleme kurulamadı, mevcut sürüm çalışmaya devam ediyor. ({})", "The update could not be installed; the current version keeps working. ({})"),
    ("Yeni sürüm başlatılamadı. Programı kapatıp aç. ({})", "Could not start the new version. Quit and open the app again. ({})"),
    ("Kolun pili {}", "Controller battery at {}"),
    ("{} profili etkin", "{} profile active"),
    ("Kol bağlandı{}", "Controller connected{}"),
    ("Kol kapandı veya uzaklaştı.{}", "It was turned off or went out of range.{}"),
    (" Son pil {}.", " Last battery level: {}."),
    ("Bağlanılamadı. İnternet bağlantını kontrol edip tekrar dene. (kod {})", "Could not connect. Check your internet connection and try again. (code {})"),
    ("Sunucu yanıt vermedi (HTTP {}). Biraz sonra tekrar dene.", "The server did not respond (HTTP {}). Try again in a moment."),
];

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCES: [(&str, &str); 14] = [
        ("driver", include_str!("driver.rs")), ("gui", include_str!("gui.rs")), ("hidhide", include_str!("hidhide.rs")),
        ("instance", include_str!("instance.rs")), ("main", include_str!("main.rs")), ("net", include_str!("net.rs")),
        ("release", include_str!("release.rs")), ("settings", include_str!("settings.rs")), ("shared", include_str!("shared.rs")),
        ("tray", include_str!("tray.rs")), ("update", include_str!("update.rs")), ("watch", include_str!("watch.rs")),
        ("win", include_str!("win.rs")), ("worker", include_str!("worker.rs")),
    ];
    /// Yorumlar ve testler dışındaki metin sabitleri: (önündeki kod, metin)
    fn literals(src: &str) -> Vec<(String, String)> {
        let src = src.split("#[cfg(test)]\nmod tests").next().unwrap();
        let mut out = vec![];
        for l in src.lines().filter(|l| !l.trim_start().starts_with("//")) {
            let (mut start, mut c, mut before) = (None, l.char_indices().peekable(), 0);
            while let Some((i, ch)) = c.next() {
                match (ch, start) {
                    ('\\', Some(_)) => { c.next(); }
                    ('"', None) => start = Some(i),
                    ('"', Some(s)) => { out.push((l[before..s].to_string(), l[s + 1..i].to_string())); before = i; start = None; }
                    _ => {}
                }
            }
        }
        out
    }
    fn raw(s: &str) -> String {
        s.replace("\\n", "\n").replace("\\\"", "\"")
    }
    #[test]
    fn every_text_is_translated() {
        let mut bad = vec![];
        for (f, src) in SOURCES {
            for (before, l) in literals(src) {
                let known = TABLE.iter().any(|t| t.0 == raw(&l));
                // write_str( gibi adlar tr( sayılmasın
                let wrapped = ["tr(", "trf("].iter().any(|w| before.strip_suffix(w).is_some_and(|b| !b.ends_with(|c: char| c.is_alphanumeric() || c == '_')));
                if wrapped && !known {
                    bad.push(format!("{f}: çevirisi yok: {l}"));
                }
                let turkish = l.chars().any(|c| "çğışöüÇĞİŞÖÜ".contains(c));
                // settings tabloları gösterilirken çevrilir; önizleme oyunu örnektir
                let allowed = f == "settings" || before.contains(": &str = ") || l == "Yarış oyunu";
                if turkish && !known || (turkish && !wrapped && !allowed) {
                    if l != "Yarış oyunu" {
                        bad.push(format!("{f}: çevrilmeyen metin: {l}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn table_is_sound() {
        for (i, (a, b)) in TABLE.iter().enumerate() {
            assert_eq!(a.matches("{}").count(), b.matches("{}").count(), "{a}");
            assert!(!b.chars().any(|c| "çğışöüÇĞİŞÖÜ".contains(c)), "{b}");
            assert!(!TABLE[..i].iter().any(|t| t.0 == *a), "iki kez: {a}");
        }
        for s in crate::settings::SOURCES.iter().chain(&crate::settings::TARGETS).chain(&crate::settings::CURVES) {
            assert!(s.is_ascii() && *s != "LT (tam)" && *s != "RT (tam)" || TABLE.iter().any(|t| t.0 == *s), "{s}");
        }
    }
    #[test]
    fn switching() {
        set(2);
        assert_eq!((tr("Sil"), pct(80).as_str(), trf("Sol {}     Sağ {}", &[&1, &"x"]).as_str()), ("Delete", "80%", "Left 1     Right x"));
        set(TR);
        assert_eq!((tr("Sil"), pct(80).as_str()), ("Sil", "%80"));
    }
}

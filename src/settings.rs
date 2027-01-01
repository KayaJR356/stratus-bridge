//! Kullanıcı ayarları; %APPDATA%\StratusBridge\ayarlar.txt içinde anahtar=değer olarak durur.
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use crate::calib::DEFAULT_CENTER;

pub const SOURCES: [&str; 15] = ["A", "B", "X", "Y", "LB", "RB", "Back", "Start", "Home", "L3", "R3", "Yukarı", "Aşağı", "Sol", "Sağ"];
/// İlk 15 hedef kaynaklarla aynı sıradadır.
pub const TARGETS: [&str; 18] = ["A", "B", "X", "Y", "LB", "RB", "Back", "Start", "Xbox tuşu", "L3", "R3", "Yukarı", "Aşağı", "Sol", "Sağ", "LT (tam)", "RT (tam)", "Kapalı"];
pub const T_LT: u8 = 15;
pub const T_RT: u8 = 16;
pub const CURVES: [&str; 3] = ["Doğrusal", "Hassas", "Hızlı"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stick {
    pub dead: u32,
    pub curve: u8,
    pub invert_y: bool,
}

/// Bir oyunun (veya ilk sırada "Genel"in) düzeni
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    /// Küçük harfle exe adı; Genel için boş
    pub exe: String,
    pub left: Stick,
    pub right: Stick,
    /// Tetiğin etkili olmaya başladığı ve tam basılı sayıldığı yüzdeler
    pub trig_lo: u32,
    pub trig_hi: u32,
    pub map: [u8; 15],
}

pub const MAP: [u8; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
pub const STICK: Stick = Stick { dead: 5, curve: 0, invert_y: false };

impl Default for Profile {
    fn default() -> Self {
        Profile { name: "Genel".into(), exe: String::new(), left: STICK, right: STICK, trig_lo: 0, trig_hi: 100, map: MAP }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// İlki her zaman Genel'dir
    pub profiles: Vec<Profile>,
    /// Ölçülen analog merkezleri: sol X, sol Y, sağ X, sağ Y
    pub center: [u8; 4],
    pub close_to_tray: bool,
    /// Gerçek kolu HidHide ile gizle
    pub hide: bool,
    pub auto_update: bool,
    /// Kol bağlanınca ve kopunca bildirim
    pub notify: bool,
    /// Home tuşu kısayolları
    pub shortcuts: bool,
    /// i18n::AUTO, TR veya EN
    pub lang: u8,
    /// Yenilikleri en son görülen sürüm
    pub seen: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { profiles: vec![Profile::default()], center: DEFAULT_CENTER, close_to_tray: true, hide: false, auto_update: true, notify: true, shortcuts: false, lang: 0, seen: String::new() }
    }
}

pub static CURRENT: LazyLock<Mutex<Settings>> = LazyLock::new(Default::default);

pub fn get() -> Settings {
    CURRENT.lock().unwrap().clone()
}

fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(60).collect::<String>().trim().to_string()
}

impl Settings {
    pub fn profile(&self, i: usize) -> &Profile {
        self.profiles.get(i).unwrap_or(&self.profiles[0])
    }
    /// Exe'nin profili; yoksa Genel
    pub fn find(&self, exe: &str) -> usize {
        self.profiles.iter().skip(1).position(|p| p.exe == exe).map_or(0, |i| i + 1)
    }
    /// Oyun için `from` düzeninin kopyasını ekler; zaten varsa onu döndürür.
    pub fn add(&mut self, exe: &str, name: &str, from: usize) -> usize {
        let exe = exe.to_lowercase();
        match self.find(&exe) {
            0 => {
                let name = clean(name);
                let p = Profile { name: if name.is_empty() { exe.clone() } else { name }, exe, ..self.profile(from).clone() };
                self.profiles.push(p);
                self.profiles.len() - 1
            }
            i => i,
        }
    }

    pub fn to_text(&self) -> String {
        let s = |n: &str, k: &Stick| format!("{n}_olu={}\n{n}_egri={}\n{n}_ters_y={}\n", k.dead, k.curve, k.invert_y as u8);
        let list = |v: &[u8]| v.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(",");
        let mut t = format!(
            "tepside_kal={}\ngizle={}\noto_guncelle={}\nbildirim={}\nkisayol={}\ndil={}\ngorulen={}\nmerkez={}\n",
            self.close_to_tray as u8, self.hide as u8, self.auto_update as u8, self.notify as u8, self.shortcuts as u8, self.lang, clean(&self.seen), list(&self.center)
        );
        for p in &self.profiles {
            if !p.exe.is_empty() {
                t += &format!("\n[{}]\nad={}\n", p.exe, clean(&p.name));
            }
            t += &format!("{}{}tetik_bas={}\ntetik_son={}\ntuslar={}\n", s("sol", &p.left), s("sag", &p.right), p.trig_lo, p.trig_hi, list(&p.map));
        }
        t
    }

    /// Bozuk veya eksik satırlar varsayılan değerde kalır. 0.4 ve öncesinin dosyası Genel olur.
    pub fn parse(text: &str) -> Settings {
        let mut r = Settings::default();
        let mut skip = false;
        for l in text.lines().map(str::trim) {
            if let Some(exe) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                let exe = exe.to_lowercase();
                // Aynı oyun iki kez yazılmışsa ilki geçerli
                skip = exe.is_empty() || r.find(&exe) != 0;
                if !skip {
                    r.profiles.push(Profile { name: exe.clone(), exe, ..Default::default() });
                }
                continue;
            }
            let Some((k, v)) = l.split_once('=').filter(|_| !skip) else { continue };
            let (k, v) = (k.trim(), v.trim());
            let game = r.profiles.len() > 1;
            let p = r.profiles.last_mut().unwrap();
            let list = || v.split(',').map(|x| x.trim().parse::<u8>()).collect::<Result<Vec<u8>, _>>().unwrap_or_default();
            match k {
                "tuslar" => {
                    if let Some(m) = <[u8; 15]>::try_from(list()).ok().filter(|m| m.iter().all(|x| (*x as usize) < TARGETS.len())) {
                        p.map = m;
                    }
                }
                "merkez" => {
                    if let Some(c) = <[u8; 4]>::try_from(list()).ok().filter(|c| c.iter().all(|x| (80..=176).contains(x))) {
                        r.center = c;
                    }
                }
                "gorulen" => r.seen = clean(v),
                "ad" if game && !clean(v).is_empty() => p.name = clean(v),
                _ => {}
            }
            let Ok(n) = v.parse::<u32>() else { continue };
            match k {
                "sol_olu" => p.left.dead = n.min(40),
                "sag_olu" => p.right.dead = n.min(40),
                "sol_egri" => p.left.curve = n.min(2) as u8,
                "sag_egri" => p.right.curve = n.min(2) as u8,
                "sol_ters_y" => p.left.invert_y = n == 1,
                "sag_ters_y" => p.right.invert_y = n == 1,
                "tetik_bas" => p.trig_lo = n.min(45),
                "tetik_son" => p.trig_hi = n.clamp(50, 100),
                "bildirim" => r.notify = n == 1,
                "kisayol" => r.shortcuts = n == 1,
                "dil" => r.lang = n.min(2) as u8,
                "gizle" => r.hide = n == 1,
                "oto_guncelle" => r.auto_update = n == 1,
                "tepside_kal" => r.close_to_tray = n == 1,
                _ => {}
            }
        }
        r
    }
}

fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("StratusBridge").join("ayarlar.txt"))
}

/// `updated`: güncelleme sonrası ilk açılış
pub fn load(updated: bool) {
    if let Some(t) = file().and_then(|p| std::fs::read_to_string(p).ok()) {
        *CURRENT.lock().unwrap() = Settings::parse(&t);
    } else if !updated {
        // İlk kurulum: gösterilecek yenilik yok
        CURRENT.lock().unwrap().seen = env!("CARGO_PKG_VERSION").into();
        save();
    }
}

pub fn save() -> bool {
    let Some(p) = file() else { return false };
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    // Önce geçici dosya: yazma yarıda kalırsa eski ayarlar korunur
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, get().to_text()).is_ok() && std::fs::rename(&tmp, &p).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut s = Settings::default();
        s.profiles[0].left = Stick { dead: 12, curve: 2, invert_y: true };
        s.profiles[0].map[0] = 17;
        s.close_to_tray = false;
        s.hide = true;
        s.auto_update = false;
        s.notify = false;
        s.shortcuts = true;
        s.lang = 2;
        s.seen = "0.5.2".into();
        s.center = [140, 120, 128, 127];
        let i = s.add("Yaris.EXE", " Yarış = hızlı\n ", 0);
        s.profiles[i].trig_lo = 10;
        s.profiles[i].trig_hi = 80;
        s.add("fps.exe", "", 0);
        assert_eq!((s.profiles[1].name.as_str(), s.profiles[1].exe.as_str()), ("Yarış = hızlı", "yaris.exe"));
        assert_eq!(s.profiles[2].name, "fps.exe");
        assert_eq!(s.profiles[1].map[0], 17);
        assert_eq!(Settings::parse(&s.to_text()), s);
    }
    #[test]
    fn old_file() {
        let s = Settings::parse("sol_olu=8\nsol_egri=1\ntetik_bas=5\ntuslar=1,0,2,3,4,5,6,7,8,9,10,11,12,13,14\ntepside_kal=0\ngizle=1\noto_guncelle=0\n");
        assert_eq!((s.profiles.len(), s.profiles[0].left.dead, s.profiles[0].map[0], s.hide, s.auto_update), (1, 8, 1, true, false));
    }
    #[test]
    fn bad_input() {
        assert_eq!(Settings::parse("tuslar=1,2\nsol_olu=abc\nçöp\nmerkez=0,0,0,0\nad=x\n[]\nsol_olu=9\n"), Settings::default());
        let s = Settings::parse("[a.exe]\nsol_olu=999\n[A.exe]\nsol_olu=1\n");
        assert_eq!((s.profiles.len(), s.profiles[1].left.dead), (2, 40));
    }
    #[test]
    fn lookup() {
        let mut s = Settings::default();
        assert_eq!(s.add("a.exe", "A", 0), 1);
        assert_eq!(s.add("A.exe", "B", 0), 1);
        assert_eq!((s.find("a.exe"), s.find("b.exe"), s.find("")), (1, 0, 0));
        assert_eq!(s.profile(9).name, "Genel");
    }
}

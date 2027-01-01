//! Kullanıcı ayarları; %APPDATA%\StratusBridge\ayarlar.txt içinde anahtar=değer olarak durur.
use std::path::PathBuf;
use std::sync::Mutex;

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

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub left: Stick,
    pub right: Stick,
    /// Tetiğin etkili olmaya başladığı ve tam basılı sayıldığı yüzdeler
    pub trig_lo: u32,
    pub trig_hi: u32,
    pub map: [u8; 15],
    pub close_to_tray: bool,
    /// Gerçek kolu HidHide ile gizle
    pub hide: bool,
    pub auto_update: bool,
}

const STICK: Stick = Stick { dead: 5, curve: 0, invert_y: false };
pub const DEFAULT: Settings = Settings {
    left: STICK,
    right: STICK,
    trig_lo: 0,
    trig_hi: 100,
    map: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14],
    close_to_tray: true,
    hide: false,
    auto_update: true,
};

pub static CURRENT: Mutex<Settings> = Mutex::new(DEFAULT);

pub fn get() -> Settings {
    CURRENT.lock().unwrap().clone()
}

impl Settings {
    pub fn to_text(&self) -> String {
        let s = |n: &str, k: &Stick| format!("{n}_olu={}\n{n}_egri={}\n{n}_ters_y={}\n", k.dead, k.curve, k.invert_y as u8);
        let map: Vec<String> = self.map.iter().map(|m| m.to_string()).collect();
        format!(
            "{}{}tetik_bas={}\ntetik_son={}\ntuslar={}\ntepside_kal={}\ngizle={}\noto_guncelle={}\n",
            s("sol", &self.left), s("sag", &self.right), self.trig_lo, self.trig_hi, map.join(","), self.close_to_tray as u8, self.hide as u8, self.auto_update as u8
        )
    }

    /// Bozuk veya eksik satırlar varsayılan değerde kalır.
    pub fn parse(text: &str) -> Settings {
        let mut r = DEFAULT;
        for (k, v) in text.lines().filter_map(|l| l.split_once('=')) {
            let (k, v) = (k.trim(), v.trim());
            if k == "tuslar" {
                let m: Vec<u8> = v.split(',').filter_map(|x| x.trim().parse().ok()).filter(|x| (*x as usize) < TARGETS.len()).collect();
                if let Ok(m) = m.try_into() {
                    r.map = m;
                }
                continue;
            }
            let Ok(n) = v.parse::<u32>() else { continue };
            match k {
                "sol_olu" => r.left.dead = n.min(40),
                "sag_olu" => r.right.dead = n.min(40),
                "sol_egri" => r.left.curve = n.min(2) as u8,
                "sag_egri" => r.right.curve = n.min(2) as u8,
                "sol_ters_y" => r.left.invert_y = n == 1,
                "sag_ters_y" => r.right.invert_y = n == 1,
                "tetik_bas" => r.trig_lo = n.min(45),
                "tetik_son" => r.trig_hi = n.clamp(50, 100),
                "oto_guncelle" => r.auto_update = n == 1,
                "gizle" => r.hide = n == 1,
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

pub fn load() {
    if let Some(t) = file().and_then(|p| std::fs::read_to_string(p).ok()) {
        *CURRENT.lock().unwrap() = Settings::parse(&t);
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
        let mut s = DEFAULT;
        s.left = Stick { dead: 12, curve: 2, invert_y: true };
        s.trig_lo = 10;
        s.trig_hi = 80;
        s.map[0] = 17;
        s.close_to_tray = false;
        s.hide = true;
        s.auto_update = false;
        assert_eq!(Settings::parse(&s.to_text()), s);
    }
    #[test]
    fn bad_input() {
        assert_eq!(Settings::parse("tuslar=1,2\nsol_olu=abc\nçöp\n"), DEFAULT);
        assert_eq!(Settings::parse("sol_olu=999\ntetik_son=3").left.dead, 40);
    }
}

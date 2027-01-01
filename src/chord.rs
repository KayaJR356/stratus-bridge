//! Home tuşuyla kısayollar ve bağlantı bildirimleri. Yalnızca mantık; Windows çağrısı yoktur.
const HOME: u16 = 1 << 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    VolumeUp,
    VolumeDown,
    Mute,
    PlayPause,
    Screenshot,
}

/// (settings::SOURCES sırasındaki tuş, iş)
const KEYS: [(u16, Action); 5] = [
    (1 << 11, Action::VolumeUp),
    (1 << 12, Action::VolumeDown),
    (1 << 13, Action::Mute),
    (1 << 14, Action::PlayPause),
    (1 << 2, Action::Screenshot),
];

#[derive(Default)]
pub struct Chords {
    last: u16,
    used: bool,
    /// Kısayolda kullanılan tuşlar, bırakılana kadar oyuna gitmez
    held: u16,
}

pub struct Out {
    pub pressed: u16,
    pub actions: Vec<Action>,
    /// Home tek başına basılıp bırakıldı: oyuna kısa bir basış gönder
    pub tap: bool,
}

impl Chords {
    /// Home basılıyken oyuna iletilmez; kısayolda kullanılmadan bırakılırsa `tap` döner.
    pub fn feed(&mut self, now: u16) -> Out {
        let (new, home) = (now & !self.last, now & HOME != 0);
        let was = self.last & HOME != 0;
        self.last = now;
        self.held &= now;
        if home && !was {
            self.used = false;
        }
        let mut actions = vec![];
        if home {
            for (k, a) in KEYS.iter().filter(|(k, _)| new & k != 0) {
                self.held |= k;
                self.used = true;
                actions.push(*a);
            }
        }
        Out { pressed: now & !HOME & !self.held, actions, tap: was && !home && !self.used }
    }
}

#[derive(Debug, PartialEq)]
pub enum Note {
    Connected(Option<u32>),
    Lost(Option<u32>),
}

/// Saniyede bir çağrılır. Kısa kopmalarda susar, pil bilgisini kısa süre bekler.
#[derive(Default)]
pub struct Link {
    shown: bool,
    count: u32,
    last: Option<u32>,
}

impl Link {
    pub fn tick(&mut self, connected: bool, battery: Option<u32>) -> Option<Note> {
        if connected && battery.is_some() {
            self.last = battery;
        }
        if connected == self.shown {
            self.count = 0;
            return None;
        }
        self.count += 1;
        let ready = if connected { battery.is_some() || self.count >= 4 } else { self.count >= 3 };
        if !ready {
            return None;
        }
        self.shown = connected;
        self.count = 0;
        Some(if connected { Note::Connected(battery) } else { Note::Lost(self.last.take()) })
    }
}

/// Saniyede bir çağrılır. Oyun 2 saniye önde kalınca bir kez haber verir;
/// oyundan kısa süre çıkıp dönünce tekrarlamaz.
#[derive(Default)]
pub struct ProfileNote {
    now: usize,
    count: u32,
    told: usize,
}

impl ProfileNote {
    pub fn tick(&mut self, profile: usize) -> bool {
        if profile != self.now {
            self.now = profile;
            self.count = 0;
        }
        self.count = self.count.saturating_add(1);
        if profile == 0 {
            if self.count >= 60 {
                self.told = 0;
            }
            return false;
        }
        let tell = self.count >= 2 && self.told != profile;
        if tell {
            self.told = profile;
        }
        tell
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_notes() {
        let mut n = ProfileNote::default();
        let mut run = |p: usize, secs: u32| (0..secs).filter(|_| n.tick(p)).count();
        assert_eq!(run(0, 5), 0);
        assert_eq!(run(1, 1), 0);
        assert_eq!(run(1, 30), 1);
        // Kısa süre masaüstüne çıkıp dönmek
        assert_eq!((run(0, 20), run(1, 30)), (0, 0));
        assert_eq!(run(2, 5), 1);
        assert_eq!(run(1, 5), 1);
        // Oyun kapandı, sonra yeniden açıldı
        assert_eq!((run(0, 61), run(1, 5)), (0, 1));
    }
    const UP: u16 = 1 << 11;
    #[test]
    fn home_alone_is_tap() {
        let mut c = Chords::default();
        let o = c.feed(HOME);
        assert!(o.pressed == 0 && !o.tap && o.actions.is_empty());
        assert!(c.feed(HOME | 1).pressed == 1);
        assert!(c.feed(0).tap);
        assert!(!c.feed(0).tap);
    }
    #[test]
    fn chord_is_hidden_from_game() {
        let mut c = Chords::default();
        c.feed(HOME);
        let o = c.feed(HOME | UP);
        assert_eq!((o.pressed, o.actions), (0, vec![Action::VolumeUp]));
        assert!(c.feed(HOME | UP).actions.is_empty());
        c.feed(HOME);
        assert_eq!(c.feed(HOME | UP).actions.len(), 1);
        // Home önce bırakılsa da yön tuşu oyuna sızmaz
        let o = c.feed(UP);
        assert!(o.pressed == 0 && !o.tap);
        c.feed(0);
        assert_eq!(c.feed(UP).pressed, UP);
    }
    #[test]
    fn key_before_home_is_not_chord() {
        let mut c = Chords::default();
        assert_eq!(c.feed(UP).pressed, UP);
        let o = c.feed(UP | HOME);
        assert!(o.pressed == UP && o.actions.is_empty());
    }
    #[test]
    fn link_notes() {
        let mut l = Link::default();
        assert!((0..10).all(|_| l.tick(false, None).is_none()));
        assert_eq!(l.tick(true, Some(80)), Some(Note::Connected(Some(80))));
        // 2 saniyelik kopma sessiz geçer
        assert!(l.tick(false, None).is_none() && l.tick(false, None).is_none() && l.tick(true, None).is_none());
        let n: Vec<_> = (0..5).filter_map(|_| l.tick(false, None)).collect();
        assert_eq!(n, [Note::Lost(Some(80))]);
        // Pil bilgisi gelmezse yine de haber ver
        let n: Vec<_> = (0..6).filter_map(|_| l.tick(true, None)).collect();
        assert_eq!(n, [Note::Connected(None)]);
    }
}

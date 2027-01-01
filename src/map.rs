//! Stratus+ Bluetooth raporu -> Xbox 360 düzeni.
//! Rapor: C4 X Y Z Rz LT RT tuşlar(1-8) tuşlar(9-15) yön -
use crate::settings::{Profile, Stick, T_LT, T_RT};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

/// Koldan okunan, ayar uygulanmamış durum
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Raw {
    /// settings::SOURCES sırasıyla basılı tuşlar
    pub pressed: u16,
    pub lt: u8,
    pub rt: u8,
    /// -1..1, yukarı pozitif
    pub l: (f32, f32),
    pub r: (f32, f32),
    /// Kalibrasyon için ham analog değerleri
    pub axes: [u8; 4],
}

pub const REPORT_ID: u8 = 0xC4;
pub const REPORT_LEN: usize = 11;

/// İlk 11 kaynağın rapordaki bitleri. 8. ve 9. bitler tetiklerin aç/kapa
/// kopyasıdır; analog değer kullanıldığı için atlanır.
const BITS: [u16; 11] = [0, 1, 3, 4, 6, 7, 10, 11, 12, 13, 14];
/// Hedeflerin XInput bitleri (settings::TARGETS sırası)
pub const XINPUT: [u16; 15] = [
    0x1000, 0x2000, 0x4000, 0x8000, 0x0100, 0x0200, 0x0020, 0x0010, 0x0400, 0x0040, 0x0080, 0x0001, 0x0002, 0x0004, 0x0008,
];

pub fn read(r: &[u8], center: &[u8; 4]) -> Option<Raw> {
    if r.len() < REPORT_LEN || r[0] != REPORT_ID {
        return None;
    }
    let raw = u16::from_le_bytes([r[7], r[8]]);
    let mut pressed = BITS.iter().enumerate().fold(0, |a, (i, b)| a | (raw >> b & 1) << i);
    const U: u16 = 1 << 11;
    const D: u16 = 1 << 12;
    const L: u16 = 1 << 13;
    const R: u16 = 1 << 14;
    pressed |= match r[9] & 0x0F {
        1 => U,
        2 => U | R,
        3 => R,
        4 => D | R,
        5 => D,
        6 => D | L,
        7 => L,
        8 => U | L,
        _ => 0,
    };
    // Merkezin iki yanı ayrı ölçeklenir: merkez kaymış olsa da uçlar tam değere ulaşır
    let x = |v: u8, c: u8| (v as f32 - c as f32) / if v > c { 255.0 - c as f32 } else { c as f32 };
    let y = |v: u8, c: u8| -x(v, c);
    Some(Raw { pressed, lt: r[5], rt: r[6], l: (x(r[1], center[0]), y(r[2], center[1])), r: (x(r[3], center[2]), y(r[4], center[3])), axes: [r[1], r[2], r[3], r[4]] })
}

fn stick((x, y): (f32, f32), s: &Stick) -> (i16, i16) {
    let dead = s.dead as f32 / 100.0;
    let mag = x.hypot(y);
    if mag <= dead || mag == 0.0 {
        return (0, 0);
    }
    // Ölü bölgenin hemen dışında sıfırdan başlar; ani sıçrama olmaz.
    let mut m = (mag - dead) / (1.0 - dead);
    if m < 1.0 {
        m = m.powf([1.0, 1.7, 0.6][s.curve.min(2) as usize]);
    }
    let out = |v: f32| ((v * m / mag).clamp(-1.0, 1.0) * 32767.0).round() as i16;
    (out(x), out(if s.invert_y { -y } else { y }))
}

fn trigger(v: u8, s: &Profile) -> u8 {
    let (lo, hi) = (s.trig_lo as f32 * 2.55, s.trig_hi as f32 * 2.55);
    (((v as f32 - lo) / (hi - lo).max(1.0)).clamp(0.0, 1.0) * 255.0).round() as u8
}

pub fn apply(r: &Raw, s: &Profile) -> Pad {
    let (lx, ly) = stick(r.l, &s.left);
    let (rx, ry) = stick(r.r, &s.right);
    let mut p = Pad { buttons: 0, lt: trigger(r.lt, s), rt: trigger(r.rt, s), lx, ly, rx, ry };
    for (i, t) in s.map.iter().enumerate().filter(|(i, _)| r.pressed >> i & 1 == 1) {
        let _ = i;
        match *t {
            T_LT => p.lt = 255,
            T_RT => p.rt = 255,
            t => p.buttons |= XINPUT.get(t as usize).copied().unwrap_or(0),
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calib::DEFAULT_CENTER as C;
    fn with(s: &str, c: &Profile) -> Pad {
        let v: Vec<u8> = s.split(' ').map(|x| u8::from_str_radix(x, 16).unwrap()).collect();
        apply(&read(&v, &C).unwrap(), c)
    }
    fn d(s: &str) -> Pad {
        with(s, &Profile::default())
    }
    // Aşağıdaki raporlar gerçek kolun test kaydından alınmıştır.
    #[test]
    fn real_buttons() {
        assert_eq!(d("C4 80 7F 80 7F 00 00 00 00 00 00"), Pad::default());
        for (s, b) in [
            ("01 00 00", 0x1000), ("02 00 00", 0x2000), ("08 00 00", 0x4000), ("10 00 00", 0x8000),
            ("40 00 00", 0x0100), ("80 00 00", 0x0200), ("00 04 00", 0x0020), ("00 08 00", 0x0010),
            ("00 10 00", 0x0400), ("00 20 00", 0x0040), ("00 40 00", 0x0080),
            ("00 00 01", 1), ("00 00 05", 2), ("00 00 07", 4), ("00 00 03", 8),
        ] {
            assert_eq!(d(&format!("C4 80 7F 80 7F 00 00 {s} 00")), Pad { buttons: b, ..Default::default() }, "{s}");
        }
    }
    #[test]
    fn real_triggers() {
        assert_eq!(d("C4 80 7F 80 7F 36 00 00 01 00 00"), Pad { lt: 0x36, ..Default::default() });
        assert_eq!(d("C4 80 7F 80 7F 00 43 00 02 00 00"), Pad { rt: 0x43, ..Default::default() });
        for v in 0..=255 {
            assert_eq!(trigger(v, &Profile::default()), v);
        }
        let c = Profile { trig_lo: 20, trig_hi: 60, ..Default::default() };
        assert_eq!((trigger(51, &c), trigger(102, &c), trigger(153, &c), trigger(255, &c)), (0, 128, 255, 255));
    }
    #[test]
    fn real_sticks() {
        assert!(d("C4 FF 5D 80 7F 00 00 00 00 00 00").lx > 32000);
        assert!(d("C4 76 00 80 7F 00 00 00 00 00 00").ly > 32000);
        assert_eq!(d("C4 80 7F FF 80 00 00 00 00 00 00").rx, 32767);
        assert!(d("C4 80 7F 6C 00 00 00 00 00 00 00").ry > 32000);
    }
    #[test]
    fn curves_monotonic() {
        for curve in 0..3 {
            for dead in [0, 5, 40] {
                let c = Stick { dead, curve, invert_y: false };
                let mut last = -1;
                for i in 0..=127 {
                    let v = stick((i as f32 / 127.0, 0.0), &c).0;
                    assert!(v >= last);
                    last = v;
                }
                assert_eq!(last, 32767);
            }
        }
    }
    #[test]
    fn remap_and_invert() {
        let mut c = Profile::default();
        c.map[0] = T_RT;
        c.map[1] = 0;
        c.map[2] = 17;
        c.left.invert_y = true;
        assert_eq!(with("C4 80 7F 80 7F 00 00 01 00 00 00", &c), Pad { rt: 255, ..Default::default() });
        assert_eq!(with("C4 80 7F 80 7F 00 00 02 00 00 00", &c).buttons, 0x1000);
        assert_eq!(with("C4 80 7F 80 7F 00 00 08 00 00 00", &c), Pad::default());
        assert!(with("C4 80 00 80 7F 00 00 00 00 00 00", &c).ly < -32000);
    }
    #[test]
    fn calibrated_center() {
        let c = [150, 110, 128, 127];
        let p = |x, y| apply(&read(&[0xC4, x, y, 128, 127, 0, 0, 0, 0, 0, 0], &c).unwrap(), &Profile::default());
        assert_eq!(p(150, 110), Pad::default());
        assert_eq!((p(255, 110).lx, p(0, 110).lx, p(150, 0).ly, p(150, 255).ly), (32767, -32767, 32767, -32767));
    }
    #[test]
    fn rejects_other() {
        assert!(read(&[0xB5; 11], &C).is_none() && read(&[0xC4; 5], &C).is_none());
    }
}

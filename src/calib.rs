//! Analog merkezini ölçer: kullanıcı her analogu birkaç kez çevirip bırakır,
//! her bırakışta durduğu yer kaydedilir. Kayan analog hep aynı yere dönmez;
//! önerilen ölü bölge bu dağılımdan hesaplanır.
pub const ROUNDS: usize = 3;
pub const DEFAULT_CENTER: [u8; 4] = [128, 127, 128, 127];
/// Merkez bundan fazla kaymışsa ölçüm hatalı ya da analog arızalı sayılır
const LIMIT: i32 = 45;
/// Bu kadar süre kıpırdamazsa bırakılmış sayılır (ms)
const REST: u64 = 700;

#[derive(Clone, Debug, Default)]
struct Stick {
    moved: bool,
    last: (u8, u8),
    since: u64,
    rests: Vec<(u8, u8)>,
}

#[derive(Clone, Debug, Default)]
pub struct Calib {
    sticks: [Stick; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Done {
    pub center: [u8; 4],
    /// Sol ve sağ için önerilen ölü bölge (%)
    pub dead: [u32; 2],
}

fn far(a: (u8, u8), b: (u8, u8)) -> i32 {
    (a.0 as i32 - b.0 as i32).abs().max((a.1 as i32 - b.1 as i32).abs())
}

impl Calib {
    /// `now` ms. Kol yalnızca değişince veri gönderdiği için veri gelmese de çağrılmalı.
    pub fn tick(&mut self, now: u64, axes: [u8; 4]) -> Option<Done> {
        for (i, s) in self.sticks.iter_mut().enumerate() {
            let p = (axes[i * 2], axes[i * 2 + 1]);
            if far(p, s.last) > 1 {
                s.last = p;
                s.since = now;
            }
            let off = far(p, (128, 127));
            if off > 90 {
                s.moved = true;
            } else if s.moved && off <= LIMIT && now.saturating_sub(s.since) >= REST && s.rests.len() < ROUNDS {
                s.rests.push(p);
                s.moved = false;
            }
        }
        if self.sticks.iter().any(|s| s.rests.len() < ROUNDS) {
            return None;
        }
        let mut d = Done { center: DEFAULT_CENTER, dead: [0; 2] };
        for (i, s) in self.sticks.iter().enumerate() {
            let mid = |f: fn(&(u8, u8)) -> u8| {
                let (lo, hi) = (s.rests.iter().map(f).min().unwrap() as u32, s.rests.iter().map(f).max().unwrap() as u32);
                ((lo + hi + 1) / 2) as u8
            };
            let c = (mid(|p| p.0), mid(|p| p.1));
            d.center[i * 2] = c.0;
            d.center[i * 2 + 1] = c.1;
            let r = s.rests.iter().map(|p| (p.0 as f32 - c.0 as f32).hypot(p.1 as f32 - c.1 as f32)).fold(0.0, f32::max);
            d.dead[i] = ((r / 127.0 * 100.0).ceil() as u32 + 3).min(30);
        }
        Some(d)
    }

    pub fn progress(&self) -> [usize; 2] {
        [self.sticks[0].rests.len(), self.sticks[1].rests.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(rests: [[(u8, u8); 3]; 2]) -> Option<Done> {
        let mut c = Calib::default();
        let mut t = 0;
        for n in 0..3 {
            for side in 0..2 {
                for (p, ms) in [((255, 127), 300), (rests[side][n], 1000)] {
                    for _ in 0..ms / 20 {
                        let mut a = [128, 127, 128, 127];
                        for s in 0..2 {
                            // Diğer analog en son bırakıldığı yerde durur
                            let q = if s == side { p } else { *rests[s].get(if s < side { n } else { n.saturating_sub(1) }).unwrap() };
                            a[s * 2] = q.0;
                            a[s * 2 + 1] = q.1;
                        }
                        t += 20;
                        if let Some(d) = c.tick(t, a) {
                            return Some(d);
                        }
                    }
                }
            }
        }
        None
    }
    #[test]
    fn healthy() {
        assert_eq!(run([[(128, 127); 3]; 2]), Some(Done { center: DEFAULT_CENTER, dead: [3, 3] }));
    }
    #[test]
    fn drifting() {
        let d = run([[(140, 120), (144, 120), (148, 124)], [(128, 127); 3]]).unwrap();
        assert_eq!(d.center, [144, 122, 128, 127]);
        assert_eq!(d.dead, [7, 3]);
    }
    #[test]
    fn untouched_or_held_never_finishes() {
        let mut c = Calib::default();
        for t in 0..2000 {
            assert_eq!(c.tick(t * 20, [128, 127, 128, 127]), None);
        }
        for t in 2000..4000 {
            assert_eq!(c.tick(t * 20, [255, 127, 190, 127]), None);
        }
        assert_eq!(c.progress(), [0, 0]);
    }
}

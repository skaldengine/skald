//! Ein Auto im Verkehr: wo auf welchem Glied, wie schnell, und was es vorhat.
use super::net::Net;
use glam::Vec3;

pub const NONE: u32 = u32::MAX;

/// Maße und Kraft einer Sorte
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    /// Halbe Länge und Breite, m
    pub long: f32,
    pub half: f32,
    /// m/s²
    pub pull: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Agent {
    pub kind: u16,
    /// Glied, das vorige und das nächste
    pub link: u32,
    pub prev: u32,
    pub next: u32,
    /// Mitte des Autos auf dem Glied, m, und Tempo, m/s
    pub s: f32,
    pub v: f32,
    /// Meter neben der Spurmitte, rechts positiv
    pub aside: f32,
    /// Sekunden, die es schon steht
    pub wait: f32,
    /// Und seit denen ihm etwas im Weg steht, das nicht zum Verkehr gehört
    pub held: f32,
    /// Es hat sich entschieden, über die Kreuzung vor ihm zu fahren. Die anderen richten sich danach
    pub goes: bool,
    /// So zügig fährt sein Mensch, 1 = wie erlaubt
    pub temper: f32,
    /// Sekunden bis zum nächsten Hupen
    pub horn: f32,
    pub dice: u64,
    /// Nicht mehr auf der Spur: Es ist angestoßen und gehört der Physik
    pub loose: bool,
}
impl Agent {
    pub(super) fn new(kind: u16, link: u32, s: f32, mut dice: u64) -> Self {
        let temper = 0.86 + 0.26 * roll(&mut dice);
        let (prev, next) = (NONE, NONE);
        Self {
            kind,
            link,
            prev,
            next,
            s,
            v: 0.0,
            aside: 0.0,
            wait: 0.0,
            held: 0.0,
            goes: false,
            temper,
            horn: 0.0,
            dice,
            loose: false,
        }
    }
    pub(super) fn roll(&mut self) -> f32 {
        roll(&mut self.dice)
    }
    /// Ort und Richtung `by` Meter vor der Mitte des Autos, auch über den Rand des Glieds hinaus
    pub fn spot(&self, net: &Net, by: f32) -> (Vec3, Vec3) {
        let link = &net.links[self.link as usize].path;
        let s = self.s + by;
        let over = s - link.len;
        let (p, d) = if s < 0.0 && self.prev != NONE {
            let l = &net.links[self.prev as usize].path;
            l.at((l.len + s).max(0.0))
        } else if over > 0.0 && self.next != NONE {
            net.links[self.next as usize].path.at(over)
        } else {
            link.at(s)
        };
        (p + super::path::right(d) * self.aside, d)
    }
    /// Beim Wechsel auf ein neues Glied: Wohin danach? Selten in eine Sackgasse
    pub(super) fn choose(&mut self, net: &Net) {
        let all = &net.links[self.link as usize].next;
        let weight = |l: &u32| {
            // Eine Kreuzung führt auf genau eine Spur
            let l = &net.links[*l as usize];
            let to = l.next.first().is_none_or(|n| net.links[*n as usize].blind);
            if to { 0.12 } else { 1.0 }
        };
        let sum: f32 = all.iter().map(weight).sum();
        let mut left = self.roll() * sum;
        self.next = NONE;
        for l in all {
            self.next = *l;
            left -= weight(l);
            if left <= 0.0 {
                break;
            }
        }
    }
}
pub(super) fn roll(d: &mut u64) -> f32 {
    *d = d.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*d >> 33) as f32 / (1u64 << 31) as f32).min(0.999_999)
}

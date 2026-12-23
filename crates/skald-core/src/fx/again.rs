//! Gerechnete Schritte noch einmal rechnen, ohne dass ihre Funken noch einmal fliegen: Was schon zu sehen war, bleibt
//! aus. Was erst beim zweiten Mal geschieht, etwa der Schuss eines Mitspielers, dessen Taste zu spät ankam, wird
//! nachgeholt und ist dann schon so alt, als wäre es gleich dabei gewesen.
use super::{Fx, Source};
use glam::Vec3;
use std::hash::{DefaultHasher, Hash, Hasher};

/// So lange zurück kann eine Runde berichtigt werden, Sekunden
const MEMORY: f64 = 2.0;
/// Bis zu diesem Abstand ist es derselbe Stoß, nur etwas berichtigt. Meter
const NEAR: f32 = 0.6;

struct Begun {
    at: f64,
    what: u64,
    pos: Vec3,
    /// Kommt in dem vor, was gerade noch einmal gerechnet wird, und wurde dort noch nicht wiedergefunden
    open: bool,
}
#[derive(Default)]
pub(super) struct Again {
    begun: Vec<Begun>,
    /// So weit liegt der Schritt, der gerade gerechnet wird, hinter dem Bild
    back: Option<f64>,
}
impl Again {
    /// Ein Schritt ist um. Nach dem letzten wiederholten gilt wieder die Gegenwart
    pub fn step(&mut self, muted: bool, now: f64, dt: f32) {
        self.back = self.back.filter(|_| muted).map(|b| (b - dt as f64).max(0.0));
        if !muted {
            self.begun.retain(|b| b.at > now - MEMORY);
        }
    }
}

impl Fx {
    /// Die Quellen von damals gelten wieder, `back` Sekunden vor dem, was zu sehen ist
    pub fn go_back(&mut self, sources: Vec<Source>, back: f32) {
        self.sources = sources;
        let from = self.stock.now - back as f64 - 1e-3;
        self.again.begun.iter_mut().for_each(|b| b.open = b.at >= from);
        self.again.back = Some(back as f64);
    }
    /// Ein Stoß soll fliegen. Antwort: wie lange er schon fliegt, oder nichts, wenn er schon zu sehen war
    pub(super) fn begin(&mut self, name: &str, part: usize, pos: Vec3) -> Option<f64> {
        let mut h = DefaultHasher::new();
        (name, part).hash(&mut h);
        let (what, a) = (h.finish(), &mut self.again);
        let late = match (self.muted, a.back) {
            (false, _) => 0.0,
            (true, None) => return None,
            (true, Some(back)) => {
                let same = |b: &&mut Begun| b.open && b.what == what && b.pos.distance_squared(pos) < NEAR * NEAR;
                if let Some(b) = a.begun.iter_mut().find(same) {
                    b.open = false;
                    return None;
                }
                back
            }
        };
        a.begun.push(Begun { at: self.stock.now - late, what, pos, open: false });
        Some(late)
    }
}

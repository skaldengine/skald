//! Wo Füße auf festen Körpern stehen: Stufen, Brücken, Steine. Jede Stelle wird einmal ertastet und dann gemerkt.
//! Im freien Gelände ohne Körper in der Nähe läuft nichts davon, dort genügt die Höhenkarte.
use super::{
    animator::{Animator, Frame},
    gait::Swing,
    math::{damp, smooth, spring},
};
use crate::phys::Ground;
use glam::{Quat, Vec3};

/// Ertastet den Boden: x, z und wie weit die Stelle von der Figur weg ist
pub type Probe<'a> = &'a dyn Fn(f32, f32, f32) -> Ground;

/// Gemerkte Stelle, auf der ein Fuß steht oder gleich stehen wird
#[derive(Clone, Copy, Debug)]
struct Tread {
    at: Vec3,
    normal: Vec3,
    entity: u32,
    /// Sekunden bis zum nächsten Ertasten, die Welt darf sich ändern
    fresh: f32,
}
impl Default for Tread {
    fn default() -> Self {
        Self { at: Vec3::ZERO, normal: Vec3::Y, entity: 0, fresh: 0.0 }
    }
}
/// Stand beider Füße auf dem, was gerade unter ihnen liegt
#[derive(Clone, Debug, Default)]
pub(super) struct Treads {
    now: [Tread; 2],
    next: [Tread; 2],
    /// Letzte Höhe jedes Fußes ohne den Schwung nach oben, und was davon noch vom vorigen Tritt übrig ist
    level: [f32; 2],
    rest: [f32; 2],
    /// Absenkung der Hüfte
    pub sink: f32,
    sink_v: f32,
    /// Wurde er im letzten Bild ertastet?
    felt: [bool; 2],
    /// Höhe des Körpers im letzten Bild und wie steil es gerade auf oder ab geht: Höhe je Weg
    body: f32,
    steep: f32,
    /// So lange noch weich angleichen, nachdem kein Körper mehr in der Nähe ist
    soft: f32,
}
/// Wohin ein Fuß in diesem Bild soll, soweit es den Boden angeht
pub(super) struct Sole {
    pub at: Vec3,
    pub yaw: f32,
    /// 0..1, während er zu `to` unterwegs ist
    pub move_: Option<f32>,
    pub to: Vec3,
}

/// Ballen und Ferse ertasten. Der Fuß steht auf dem höheren von beiden, so steckt er nie in einer Stufe.
fn feel(f: &Frame, probe: Probe, at: Vec3, yaw: f32) -> Tread {
    let away = Vec3::new(at.x - f.i.pos.x, 0.0, at.z - f.i.pos.z).length();
    let ahead = Quat::from_rotation_y(yaw.to_radians()) * Vec3::NEG_Z * f.u;
    let (ball, heel) = (at + ahead * 0.11, at - ahead * 0.06);
    let (a, b) = (probe(ball.x, ball.z, away), probe(heel.x, heel.z, away));
    if a.entity == 0 && b.entity == 0 {
        let c = probe(at.x, at.z, away);
        return Tread { at: Vec3::new(at.x, c.y, at.z), normal: c.normal, entity: c.entity, fresh: 0.2 };
    }
    let top = if a.y >= b.y { a } else { b };
    // Fast gleich hoch: die Sohle liegt auf der Fläche, sonst hängt ein Ende über der Kante
    let flat = (a.y - b.y).abs() < 0.12 * f.u;
    let (y, n) = if flat { ((a.y + b.y) * 0.5, (a.normal + b.normal).normalize_or(Vec3::Y)) } else { (top.y, Vec3::Y) };
    let normal = if n.y < 0.75 { n.lerp(Vec3::Y, 0.6).normalize() } else { n };
    Tread { at: Vec3::new(at.x, y, at.z), normal, entity: top.entity, fresh: 0.2 }
}
/// Gemerkte Stelle, wenn sie noch stimmt. `new`: sie wurde neu ertastet
fn keep(t: &mut Tread, f: &Frame, probe: Probe, (at, yaw): (Vec3, f32), slack: f32, new: &mut bool) -> Tread {
    t.fresh -= f.dt;
    if t.fresh <= 0.0 || (t.at.x - at.x).abs().max((t.at.z - at.z).abs()) > slack {
        *t = feel(f, probe, at, yaw);
        *new = true;
    }
    *t
}

impl Animator {
    /// Höhe, Normale und Ding unter Fuß `k`. Unterwegs steigt er früh und sinkt spät, damit er keine Kante streift.
    pub(super) fn tread(&mut self, f: &Frame, k: usize, s: &Sole) -> Ground {
        let felt = std::mem::replace(&mut self.treads.felt[k], f.probe.is_some());
        let Some(probe) = f.probe else {
            let (y, normal) = (f.ground)(s.at.x, s.at.z);
            let y = self.ease_level(f, k, y, felt);
            return Ground { y, normal, entity: f.i.on, free: 1.0 };
        };
        let (slack, mut new) = (0.02 * f.u, !felt);
        let g = match s.move_ {
            None => keep(&mut self.treads.now[k], f, probe, (s.at, s.yaw), slack, &mut new),
            Some(q) => {
                let to = keep(&mut self.treads.next[k], f, probe, (s.to, s.yaw), slack * 3.0, &mut new);
                let mut from = self.treads.now[k];
                if from.at.distance(s.at) > 2.0 * f.u {
                    from = feel(f, probe, s.at, s.yaw);
                    self.treads.now[k] = from;
                    new = true;
                }
                let d = to.at.y - from.at.y;
                let h = smooth(if d > 0.0 { q * 1.3 } else { q * 1.8 - 0.8 }.clamp(0.0, 1.0));
                // Unterwegs über alles hinweg, was gerade und gleich unter ihm liegt
                let way = (s.to - s.at).with_y(0.0).clamp_length_max(0.14 * f.u);
                let under = feel(f, probe, s.at + way, s.yaw).at.y.max(feel(f, probe, s.at, s.yaw).at.y);
                let y = (from.at.y + d * h).max(under.min(from.at.y.max(to.at.y)));
                new = new || y - self.treads.level[k] > 0.06 * f.u;
                Tread {
                    at: Vec3::new(s.at.x, y, s.at.z),
                    normal: from.normal.lerp(to.normal, h).normalize_or(Vec3::Y),
                    entity: if q > 0.5 { to.entity } else { from.entity },
                    fresh: 0.0,
                }
            }
        };
        Ground { y: self.ease_level(f, k, g.at.y, new), normal: g.normal, entity: g.entity, free: 1.0 }
    }
    /// Höhe eines Fußes. Ein neuer Tritt (`new`) darf springen, der Fuß holt den Sprung weich ein.
    fn ease_level(&mut self, f: &Frame, k: usize, y: f32, new: bool) -> f32 {
        let t = &mut self.treads;
        if self.fresh || f.i.airborne || t.soft <= 0.0 {
            t.rest[k] = 0.0;
        } else if new {
            // Ein laufender Fuß bewegt sich auch so ein Stück, das zählt nicht als Sprung
            let gap = t.level[k] - y;
            t.rest[k] = gap.signum() * (gap.abs() - 0.01 * f.u).max(0.0);
        }
        t.rest[k] *= 1.0 - damp(30.0, f.dt);
        t.level[k] = y + t.rest[k];
        t.level[k]
    }
    /// Am Anfang eines Bildes: Liegt etwas Festes in der Nähe?
    pub(super) fn notice(&mut self, f: &Frame) {
        self.treads.soft = if f.probe.is_some() { 0.4 } else { self.treads.soft - f.dt };
    }
    /// Wie steil der Weg über feste Körper gerade ist, 0 im freien Gelände
    pub(super) fn steepness(&mut self, f: &Frame) -> f32 {
        let (t, y) = (&mut self.treads, f.i.pos.y);
        let rise = (y - std::mem::replace(&mut t.body, y)).abs() / f.dt.max(1e-3);
        let run = f.i.vel.length();
        let want = if f.probe.is_some() && run > 0.3 * f.u && !f.i.airborne { rise / run } else { 0.0 };
        t.steep += (want.min(1.0) - t.steep) * damp(9.0, f.dt);
        if t.soft > 0.0 { t.steep } else { 0.0 }
    }
    /// Hüfte weich auf `y` senken
    pub(super) fn ease_sink(&mut self, f: &Frame, y: f32) -> f32 {
        let t = &mut self.treads;
        if self.fresh || t.soft <= 0.0 {
            (t.sink, t.sink_v) = (y, 0.0);
        } else {
            let mut off = t.sink - y;
            spring(&mut off, &mut t.sink_v, 16.0, f.dt);
            t.sink = y + off;
        }
        t.sink
    }
    /// Die Figur wird getragen: Füße, die am Boden stehen, fahren mit. `turn` in Grad
    pub fn ride(&mut self, carry: &dyn Fn(Vec3) -> Vec3, turn: f32) {
        self.beast.ride(carry, turn);
        for s in &mut self.feet {
            s.ride(carry, turn);
        }
        if let Some(m) = &mut self.motion {
            m.ride(carry, turn);
        }
        let t = &mut self.treads;
        for k in 0..2 {
            t.level[k] += carry(t.now[k].at).y - t.now[k].at.y;
        }
        for t in t.now.iter_mut().chain(&mut t.next) {
            t.at = carry(t.at);
        }
    }
}
impl Treads {
    /// Ohne Boden: Fuß `k` ist auf der Höhe `y`, von dort aus tritt er wieder auf
    pub fn lift(&mut self, k: usize, y: f32) {
        self.level[k] = y;
        (self.now[k], self.next[k]) = Default::default();
        self.body = y;
    }
    /// An einen anderen Ort der Welt. Was unter den Füßen liegt, wird dort neu ertastet.
    pub fn shift(&mut self, by: Vec3) {
        for t in self.now.iter_mut().chain(&mut self.next) {
            t.at += by;
            t.fresh = 0.0;
        }
        self.level.iter_mut().for_each(|y| *y += by.y);
        self.body += by.y;
    }
}
impl Swing {
    /// Anteil des Wegs durch die Luft, `None` am Boden
    pub fn way(&self) -> Option<f32> {
        (self.left > 0.0).then_some(self.air)
    }
}

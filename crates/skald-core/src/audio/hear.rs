//! Wie ein Klang beim Hörer ankommt: Entfernung, Luft, Richtung, Hindernisse, Raum.
use super::item::{Item, Place};
use crate::{
    acoustics::{AIR, Acoustics, Heard, Room},
    world::World,
};
use glam::{Mat3, Vec3};
use skald_sound::{
    SPEED,
    dsp::Hall,
    mixer::{ECHOES, Params, Tap},
};

/// Anteil des einfachen Halls, wenn die Szene keinen Raum berechnet
const PLAIN: f32 = 0.16;

/// Wo die Kamera steht, wohin sie sieht, wie schnell sie ist
#[derive(Clone, Copy)]
pub(super) struct Ear {
    pub pos: Vec3,
    /// Achsen des Kopfes: rechts, oben, hinten
    pub axes: Mat3,
    pub speed: Vec3,
    begun: bool,
}
impl Default for Ear {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, axes: Mat3::IDENTITY, speed: Vec3::ZERO, begun: false }
    }
}
impl Ear {
    pub fn at(&self, w: &World, dt: f32) -> Self {
        let pos = w.seen_from.unwrap_or(w.cam.pos);
        // Eine kaputte Kamera hört weiter von dort, wo sie zuletzt war
        if !(pos.is_finite() && w.cam.pos.is_finite() && w.cam.target.is_finite()) {
            return Self { speed: Vec3::ZERO, begun: false, ..*self };
        }
        let back = (w.cam.pos - w.cam.target).normalize_or(Vec3::Z);
        let right = Vec3::Y.cross(back).normalize_or(Vec3::X);
        let v = (pos - self.pos) / dt.max(1e-3);
        // Ein Schnitt ist keine Bewegung
        let still = !self.begun || w.cut || v.length() > 90.0;
        let speed = if still { Vec3::ZERO } else { self.speed.lerp(v, 0.25) };
        Self { pos, axes: Mat3::from_cols(right, back.cross(right), back), speed, begun: true }
    }
    /// Richtung aus Sicht des Kopfes
    pub fn turn(&self, d: Vec3) -> Vec3 {
        self.axes.transpose() * d
    }
}
/// Hall für Szenen ohne eigenen Raum
pub(super) fn plain_hall() -> Hall {
    Hall { rt: [1.5, 1.2, 0.6], path: 9.0, level: 1.0, sides: [1.0; 8] }
}
/// Der Hall aller Spieler an diesem Bildschirm
pub(super) fn hall(a: &Acoustics, ear: &Ear, w: &World) -> Hall {
    let first = hall_of(&a.here.room, ear.axes);
    if a.more.is_empty() {
        return first;
    }
    let others = a.more.iter().zip(w.other_ears()).map(|(n, (_, turn))| hall_of(&n.room, turn.transpose() * ear.axes));
    merge(&std::iter::once(first).chain(others).collect::<Vec<_>>())
}
/// Ein Hall für mehrere Räume: so stark wie der stärkste, und je stärker einer hallt, desto mehr klingt er wie dieser.
/// Jeder Klang bekommt davon so viel, wie es bei dem hallt, der ihn hört (`Acoustics::share`)
fn merge(all: &[Hall]) -> Hall {
    let sum: f32 = all.iter().map(|h| h.level * h.level).sum();
    if sum <= 1e-12 {
        return all[0];
    }
    let mean = |of: &dyn Fn(&Hall) -> f32| all.iter().map(|h| of(h) * h.level * h.level).sum::<f32>() / sum;
    Hall {
        rt: std::array::from_fn(|i| mean(&|h| h.rt[i])),
        path: mean(&|h| h.path),
        level: all.iter().map(|h| h.level).fold(0.0, f32::max),
        sides: std::array::from_fn(|i| mean(&|h| h.sides[i])),
    }
}
fn hall_of(r: &Room, head: Mat3) -> Hall {
    // Der Raum steht fest, der Kopf dreht sich darin
    let sides = std::array::from_fn(|i| {
        let d = head * crate::acoustics::corner(i);
        let w: [f32; 8] = std::array::from_fn(|k| crate::acoustics::corner(k).dot(d).max(0.0).powi(4));
        (w.iter().zip(r.sides).map(|(w, s)| w * s * s).sum::<f32>() / w.iter().sum::<f32>().max(1e-4)).sqrt()
    });
    Hall { rt: r.decay, path: r.path, level: r.level, sides }
}
/// Abnahme mit der Entfernung. Mit Größe wie in Wirklichkeit, sonst die einfache Kurve, die am Rand der Hörweite endet
pub(super) fn fall(d: f32, size: Option<f32>, range: f32) -> f32 {
    let k = (1.0 - d / range.max(0.1)).clamp(0.0, 1.0);
    match size {
        Some(s) => s / d.max(s) * (k * 5.0).min(1.0),
        None => k * k / (1.0 + d * 0.06),
    }
}
fn air(d: f32) -> [f32; 3] {
    AIR.map(|a| (-a * d * 0.5).exp())
}
/// Was von einer Quelle zu hören ist, ohne die Geometrie zu fragen
pub(super) struct Spot {
    pub dir: Vec3,
    pub near: Vec3,
    pub dist: f32,
    pub spread: f32,
    pub loud: f32,
    /// Wo der Klang wirklich ist. `near` und `dir` gelten vom ersten Spieler aus
    pub src: Vec3,
    /// Wer ihn hört, wenn es nicht der erste ist
    pub other: Option<Other>,
}
/// Ein anderer Spieler an diesem Bildschirm: seine Nummer, sein Ohr und die Drehung aus seiner Sicht in die des ersten
#[derive(Clone, Copy)]
pub(super) struct Other {
    pub nr: usize,
    pub pos: Vec3,
    pub turn: Mat3,
}
/// Alle hören dieselben Lautsprecher. Ein Klang kommt deshalb so an, wie ihn der nächste Spieler hört: Er rückt neben
/// den ersten. `None`, wenn das der erste selbst ist
fn nearer(ear: &Ear, w: &World, far: impl Fn(Vec3) -> f32) -> Option<Other> {
    if w.panes.more.is_empty() {
        return None;
    }
    let (mut best, mut who) = (far(ear.pos), None);
    for (k, (pos, turn)) in w.other_ears().enumerate() {
        let d = far(pos);
        if d < best {
            (best, who) = (d, Some(Other { nr: k + 1, pos, turn }));
        }
    }
    who
}
impl super::Audio {
    /// Ort des Ohrs, das dieser Stelle am nächsten ist
    pub(super) fn ear_by(&self, p: Vec3, w: &World) -> Vec3 {
        nearer(&self.ear, w, |at| at.distance_squared(p)).map_or(self.ear.pos, |o| o.pos)
    }
}
impl Item {
    pub fn spot(&self, ear: &Ear, w: &World) -> Option<Spot> {
        let p = match &self.place {
            Place::Flat | Place::Outside => return None,
            Place::At(p) => *p,
            Place::On(id, off) => w.get(*id).map(|e| e.pos + *off).or(self.at)?,
            Place::Along(s, half) => {
                let size = self.size.unwrap_or(2.0);
                let other = nearer(ear, w, |at| s.view(at, size, *half).dist);
                let v = s.view(other.map_or(ear.pos, |o| o.pos), size, *half);
                let edge = ((1.0 - v.dist / self.range) * 5.0).clamp(0.0, 1.0);
                let (src, dir) = (v.near, other.map_or(v.dir, |o| o.turn * v.dir));
                let near = other.map_or(src, |o| ear.pos + o.turn * (src - o.pos));
                return Some(Spot { dir, near, dist: v.dist, spread: v.spread, loud: v.loud * edge, src, other });
            }
        };
        let (src, other) = (p, nearer(ear, w, |at| p.distance_squared(at)));
        let p = other.map_or(p, |o| ear.pos + o.turn * (p - o.pos));
        let (d, l) = (p - ear.pos, p.distance(ear.pos));
        // Wer in der Quelle steht, hört sie von überall
        let size = self.size.unwrap_or(0.4);
        let spread = 1.0 - l / (l * l + size * size * 0.5).sqrt().max(1e-3);
        Some(Spot {
            dir: d.normalize_or(Vec3::NEG_Z),
            near: p,
            dist: l,
            spread,
            loud: fall(l, self.size, self.range).max(self.least),
            src,
            other,
        })
    }
    /// Tempo auf den Hörer zu verschiebt die Tonhöhe
    pub fn shift(&mut self, now: Vec3, ear: &Ear, dt: f32) {
        // Verliert das Ding kurz seinen Ort, bliebe die Tonhöhe sonst für immer kaputt
        if !now.is_finite() {
            return;
        }
        let v = self.at.map_or(Vec3::ZERO, |a| (now - a) / dt.max(1e-3));
        self.at = Some(now);
        let to = (ear.pos - now).normalize_or(Vec3::Y);
        let fast = v.length() > 120.0;
        let k = if fast { 1.0 } else { (SPEED - ear.speed.dot(to)) / (SPEED - v.dot(to)).max(60.0) };
        let k = 1.0 + (k.clamp(0.5, 2.0) - 1.0) * self.rule.doppler;
        self.doppler += (k - self.doppler) * (1.0 - (-dt / 0.06).exp());
    }
    /// `room`: um den, der ihn hört, und sein Anteil am gemeinsamen Hall
    pub fn params(&self, s: &Spot, ear: &Ear, room: Option<(&Room, f32)>) -> Params {
        let own = self.own();
        let mut p =
            Params { pitch: self.pitch * self.doppler * self.followed[1], spread: s.spread, ..Default::default() };
        let h: &Heard = &self.heard;
        let near = air(s.dist);
        let straight = h.direct.map(|d| d * s.loud);
        // Zwei Wege, einer durch die Wand und einer um die Ecke: Ihre Energien zählen zusammen
        let (bent, way) = h.around.map_or(([0.0; 3], s.dist), |(g, way, _)| {
            let l = s.loud.max(1e-6) / fall(s.dist, self.size, self.range).max(1e-6);
            (g.map(|g| g * fall(way, self.size, self.range) * l.min(4.0)), way)
        });
        let far = air(way);
        p.bands = [0, 1, 2].map(|i| ((straight[i] * near[i]).powi(2) + (bent[i] * far[i]).powi(2)).sqrt());
        // Von vorn auf beiden Ohren so laut wie die Datei
        p.gain = own * std::f32::consts::SQRT_2;
        let e = |b: [f32; 3]| b[0] * b[0] * 0.3 + b[1] * b[1] + b[2] * b[2] * 0.5;
        let dir = h.around.map_or(s.dir, |a| (s.dir * e(straight) + a.2 * e(bent)).normalize_or(s.dir));
        p.dir = ear.turn(dir);
        p.send = match room {
            None => p.bands.map(|b| b * own * PLAIN * self.rule.space),
            Some((r, share)) => {
                // Im selben Raum ist der Hall überall gleich laut, von weit her kommt weniger herein
                let power = own * self.size.unwrap_or(1.0).min(12.0) * self.rule.space * share;
                let reach = (r.size * 1.5 / s.dist.max(0.1)).min(1.0);
                [0, 1, 2].map(|i| {
                    let pass = (h.direct[i].powi(2) + h.around.map_or(0.0, |a| a.0[i].powi(2))).sqrt().min(1.0);
                    power * reach * pass * near[i]
                })
            }
        };
        p.taps = self.taps.map(|t| Tap { gain: t.gain * own, dir: ear.turn(t.dir), ..t });
        p
    }
    /// Anteil eines Grundgeräuschs, der rundherum zu hören ist
    pub fn inside(&self, r: Option<&Room>) -> f32 {
        r.filter(|_| self.sky).map_or(1.0, wide)
    }
    /// Grundgeräusch von draußen, wie es durch die Öffnungen hereinkommt. `turn`: aus der Sicht dessen, um den der Raum
    /// ist, in die des ersten
    pub fn outside(&self, ear: &Ear, (room, share): (&Room, f32), turn: Mat3) -> Params {
        let lead = room.out.length();
        let g = room.open.max(0.0006).sqrt() * (1.0 - wide(room));
        Params {
            gain: self.own() * g * std::f32::consts::SQRT_2,
            pitch: self.pitch * self.followed[1],
            bands: [1.0, 0.85, 0.6],
            dir: ear.turn(turn * room.out.normalize_or(Vec3::Y)),
            spread: (1.0 - lead).clamp(0.0, 1.0),
            send: [self.own() * room.open.sqrt() * 0.3 * share; 3],
            fine: true,
            taps: [Tap::default(); ECHOES],
        }
    }
}
/// Wie sehr man selbst draußen ist, 0..1
pub(super) fn wide(r: &Room) -> f32 {
    let k = ((r.open - 0.25) / 0.45).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn a_camera_that_was_lost_for_a_moment_hears_again() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        let mut e = Ear::default().at(&w, 0.02);
        let good = w.cam.pos;
        w.cam.pos = Vec3::NAN;
        e = e.at(&w, 0.02);
        assert!(e.pos == good && e.speed == Vec3::ZERO);
        w.cam.pos = good + Vec3::X * 0.1;
        e = e.at(&w, 0.02).at(&w, 0.02);
        assert!(e.pos == w.cam.pos && e.speed.is_finite());
    }
    #[test]
    fn two_rooms_ring_like_the_one_that_rings_more() {
        let of = |rt: f32, path: f32, level: f32| Hall { rt: [rt; 3], path, level, sides: [1.0; 8] };
        let (cave, field) = (of(4.0, 12.0, 0.8), of(0.3, 60.0, 0.02));
        let h = merge(&[field, cave]);
        assert!(h.level == 0.8 && (h.rt[1] - 4.0).abs() < 0.01 && (h.path - 12.0).abs() < 0.1, "{h:?}");
        assert!((h.sides[3] - 1.0).abs() < 1e-5);
        // Wo es gar nicht hallt, zählt der erste
        assert_eq!(merge(&[of(0.3, 9.0, 0.0), of(2.0, 5.0, 0.0)]).path, 9.0);
    }
    #[test]
    fn sound_with_a_size_halves_with_the_distance() {
        assert_eq!(fall(1.0, Some(2.0), 200.0), 1.0);
        assert!((fall(8.0, Some(2.0), 200.0) / fall(16.0, Some(2.0), 200.0) - 2.0).abs() < 1e-4);
        assert_eq!(fall(200.0, Some(2.0), 200.0), 0.0);
        // Die alte Kurve bleibt
        assert!((fall(10.0, None, 20.0) - 0.25 / 1.6).abs() < 1e-6);
    }
}

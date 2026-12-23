//! Ein Stück Land mit seinen Pflanzen, so wie es ins Bild kommt. Was hinter der Kamera steht, wird nicht hingestellt, und
//! was vorn steht, bleibt stehen, bis sich etwas geändert hat: Zehntausend Dinge je Bild neu aufzuschreiben, kostet den
//! Prozessor mehr als alles andere im Spiel.
use super::{Key, RINGS};
use crate::view::{Camera, Instance};
use glam::{Mat4, Vec2, Vec3, Vec3Swizzles};

/// Eine Pflanze, fertig zum Hinstellen
pub(super) struct Sown {
    pub id: u64,
    pub xform: Mat4,
    pub kind: u16,
    pub model: u16,
    pub variation: f32,
    pub hue: f32,
    pub far: f32,
}
/// Wie hoch die Pflanzen eines Rings werden, in Metern
const TALL: [f32; 5] = [2.0, 4.0, 15.0, 40.0, 60.0];
/// So nah stehen auch die Pflanzen neben dem Bild da, denn ihre Schatten fallen hinein. Gras wirft keine
const BESIDE: [f32; 5] = [0.0, 25.0, 60.0, 150.0, 250.0];

pub(super) struct Cell {
    pub sown: Vec<Sown>,
    /// Bild, in dem es zuletzt gebraucht wurde
    pub seen: u64,
    mid: Vec3,
    radius: f32,
    edge: f32,
    /// Art → mittlere Sichtweite, Zahl
    kinds: Vec<(f32, f32)>,
    /// Je Kamera
    made: Vec<Made>,
    /// 0 bis 1, je Stück anders: Nicht alle sollen im selben Bild neu rechnen
    phase: f32,
}
/// Fertige Dinge für eine Kamera
struct Made {
    list: Vec<Instance>,
    /// Kamera, Stand und Grenze, für die sie gelten
    of: (Vec3, u64, f32),
    shown: u64,
}
impl Default for Made {
    fn default() -> Self {
        Self { list: vec![], of: (Vec3::ZERO, u64::MAX, 1.0), shown: 0 }
    }
}
impl Cell {
    pub fn new(k: Key, sown: Vec<Sown>, seen: u64) -> Self {
        let (ring, edge) = (k.ring as usize, RINGS[k.ring as usize].0);
        let y = |p: &Sown| p.xform.w_axis.y;
        let lo = sown.iter().map(y).fold(f32::MAX, f32::min).min(1e6);
        let hi = sown.iter().map(y).fold(f32::MIN, f32::max).max(lo) + TALL[ring];
        let half = Vec3::new(edge, hi - lo, edge) * 0.5;
        let at = k.lo();
        let mut kinds: Vec<(f32, f32)> = vec![];
        for p in &sown {
            let i = p.kind as usize;
            if kinds.len() <= i {
                kinds.resize(i + 1, (0.0, 0.0));
            }
            kinds[i] = (kinds[i].0 + p.far, kinds[i].1 + 1.0);
        }
        kinds.retain(|k| k.1 > 0.0);
        kinds.iter_mut().for_each(|k| k.0 /= k.1);
        Self {
            sown,
            seen,
            mid: Vec3::new(at.x, lo, at.y) + half,
            radius: half.length(),
            edge,
            kinds,
            made: vec![],
            phase: (k.x as f32 * 0.618 + k.z as f32 * 0.382).rem_euclid(1.0),
        }
    }
    /// Steht davon etwas im Bild oder wirft einen Schatten hinein?
    pub fn visible(&self, c: &Camera, ring: u8, far: f32) -> bool {
        let (d, r) = (self.mid - c.pos, self.radius);
        let away = d.length() - r;
        if away > far {
            return false;
        }
        away <= BESIDE[ring as usize] || in_cone(c, d, r)
    }
    /// Die fertigen Dinge für Kamera `k` an der Stelle `eye`. `step`: So weit darf sie gehen, bevor neu gerechnet wird
    pub fn show(
        &mut self,
        (k, eye): (usize, Vec3),
        (mark, limit): (u64, f32),
        step: f32,
        n: u64,
        make: impl FnOnce(&[Sown], &mut Vec<Instance>),
    ) -> &[Instance] {
        let step = step * (0.7 + 0.6 * self.phase);
        let turn = (n + (self.phase * 8.0) as u64).is_multiple_of(8);
        if self.made.len() <= k {
            self.made.resize_with(k + 1, Made::default);
        }
        let m = &mut self.made[k];
        let old = m.of.1 != mark || turn && m.of.2 != limit;
        if old || m.of.0.distance_squared(eye) > step * step {
            m.list.clear();
            make(&self.sown, &mut m.list);
            m.of = (eye, mark, limit);
        }
        m.shown = n;
        &m.list
    }
    /// Liegt etwas davon in diesem Rechteck?
    pub fn meets(&self, lo: Vec2, hi: Vec2) -> bool {
        let (mid, half) = (self.mid.xz(), self.edge * 0.5 + 2.0);
        (mid + half).cmpge(lo).all() && (mid - half).cmple(hi).all()
    }
    /// Beim nächsten Mal neu hinstellen
    pub fn renew(&mut self) {
        self.made.iter_mut().for_each(|m| m.of.1 = u64::MAX);
    }
    /// Lange nicht im Bild: Der Platz wird frei
    pub fn rest(&mut self, n: u64) {
        for m in self.made.iter_mut().filter(|m| m.shown + 120 < n && m.list.capacity() > 0) {
            (m.list, m.of.1) = (vec![], u64::MAX);
        }
    }
}
/// Kugel gegen den Kegel um das Bild. Reicht bis zum Seitenverhältnis 2,4 zu 1
fn in_cone(c: &Camera, d: Vec3, r: f32) -> bool {
    let f = (c.target - c.pos).normalize_or(Vec3::NEG_Z);
    let half = ((c.fov.clamp(1.0, 170.0).to_radians() * 0.5).tan() * 2.6).atan();
    let (along, side) = (d.dot(f), d.cross(f).length());
    // Abstand zur schrägen Wand des Kegels
    side * half.cos() - along * half.sin() <= r && along > -r
}
/// Bis zu welchem Teil ihrer Sichtweite Pflanzen stehen dürfen, damit es nicht mehr als `most` werden. Aus den Stücken
/// geschätzt statt gezählt, dann ändert es sich stetig. `share`: wie viele je Entfernung überhaupt stehen
pub(super) fn limit<'a>(
    cells: impl Iterator<Item = &'a Cell>,
    eye: Vec3,
    most: usize,
    share: impl Fn(f32) -> f32,
) -> f32 {
    const N: usize = 64;
    let mut bins = [0f32; N];
    for c in cells {
        let (d, r) = (c.mid.distance(eye), c.radius);
        for (far, count) in &c.kinds {
            let (a, b) = (((d - r) / far).max(0.0), (d + r) / far);
            let (i, j) = ((a * N as f32) as usize, (b * N as f32) as usize);
            let each = count / (j - i + 1) as f32;
            for (k, bin) in bins.iter_mut().enumerate().take(j + 1).skip(i) {
                *bin += each * share(k as f32 / N as f32);
            }
        }
    }
    let mut sum = 0.0;
    for (k, b) in bins.iter().enumerate() {
        if sum + b > most as f32 {
            return ((k as f32 + (most as f32 - sum) / b) / N as f32).max(1e-3);
        }
        sum += b;
    }
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cell(x: i32, z: i32, count: usize) -> Cell {
        let k = Key { ring: 2, x, z };
        let at = |i: usize| k.lo() + Vec2::new((i * 37 % 64) as f32, (i * 11 % 64) as f32);
        let one = |i: usize| Sown {
            id: i as u64,
            xform: Mat4::from_translation(Vec3::new(at(i).x, 0.0, at(i).y)),
            kind: 0,
            model: 0,
            variation: 0.5,
            hue: 0.5,
            far: 300.0,
        };
        Cell::new(k, (0..count).map(one).collect(), 0)
    }
    #[test]
    fn only_what_is_in_front_or_near() {
        let c = Camera { pos: Vec3::new(0.0, 2.0, 0.0), target: Vec3::new(0.0, 2.0, -10.0), ..Default::default() };
        assert!(cell(0, -4, 9).visible(&c, 2, 300.0), "ahead");
        assert!(!cell(0, 4, 9).visible(&c, 2, 300.0), "behind");
        assert!(cell(0, 0, 9).visible(&c, 2, 300.0), "behind, but near enough for a shadow");
        assert!(!cell(0, -9, 9).visible(&c, 2, 300.0), "too far");
    }
    #[test]
    fn the_limit_keeps_the_number() {
        let all: Vec<Cell> = (-6..6).flat_map(|x| (-6..6).map(move |z| cell(x, z, 100))).collect();
        let eye = Vec3::ZERO;
        assert_eq!(limit(all.iter(), eye, 20000, |_| 1.0), 1.0);
        let l = limit(all.iter(), eye, 3000, |_| 1.0);
        let n = all.iter().flat_map(|c| &c.sown).filter(|p| p.xform.w_axis.truncate().length() < l * p.far).count();
        assert!((2400..3600).contains(&n), "{n} with {l}");
    }
    #[test]
    fn made_once_until_something_changes() {
        let (mut c, mut made) = (cell(0, 0, 3), 0);
        for (eye, mark, want) in [(0.0, 1, 1), (0.5, 1, 1), (2.0, 1, 2), (2.0, 2, 3)] {
            c.show((0, Vec3::X * eye), (mark, 1.0), 1.0, 1, |_, _| made += 1);
            assert_eq!(made, want);
        }
        // Eine neue Grenze eilt nicht, kommt aber binnen acht Bildern an
        for n in 0..8 {
            c.show((0, Vec3::X * 2.0), (2, 0.5), 1.0, n, |_, _| made += 1);
        }
        assert_eq!(made, 4);
        // Eine zweite Kamera woanders nimmt der ersten nichts weg
        for k in [1, 0, 1, 0] {
            c.show((k, Vec3::X * (2.0 + 50.0 * k as f32)), (2, 0.5), 1.0, 1, |_, _| made += 1);
        }
        assert_eq!(made, 5);
    }
}

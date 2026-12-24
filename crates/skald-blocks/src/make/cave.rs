//! Höhlen: Gänge, wo zwei Rauschflächen sich schneiden, und Hallen, wo ein drittes Rauschen hoch steht. Gerechnet wird
//! nur jeder vierte Punkt, dazwischen geht es gerade weiter.
use crate::{cell::EDGE, desc::CaveDesc, noise::solid};
use glam::{DVec3, IVec3, Vec3};

const CELL: i32 = 4;
const SIDE: i32 = EDGE / CELL + 1;

pub struct Caves {
    desc: CaveDesc,
    seed: u32,
}
/// Das Gestein eines Stücks
pub struct Hollow {
    /// Beide Flächen der Gänge und die Hallen
    at: Vec<Vec3>,
    wide: f32,
    hall: f32,
}
impl Caves {
    pub fn new(d: &CaveDesc, seed: u32) -> Self {
        Self { desc: *d, seed }
    }
    pub fn any(&self) -> bool {
        self.desc.tunnels > 0.0 || self.desc.halls > 0.0
    }
    /// So nah an null müssen beide Flächen sein, im Quadrat, und ab hier steht das dritte Rauschen hoch genug
    fn limits(&self) -> (f32, f32) {
        let t = if self.desc.tunnels > 0.0 { 0.05 + 0.11 * self.desc.tunnels } else { 0.0 };
        (t * t, if self.desc.halls > 0.0 { 0.62 - 0.3 * self.desc.halls } else { 9.0 })
    }
    fn sample(&self, p: IVec3) -> Vec3 {
        let p = p.as_dvec3();
        let q = p / self.desc.wide as f64;
        // Gänge laufen eher waagerecht: In der Höhe ändert sich alles schneller
        let t = q * DVec3::new(1.0, 1.7, 1.0);
        let h = q * DVec3::new(0.7, 1.3, 0.7);
        // Nach unten hin werden Hallen häufiger, dicht unter dem Boden gibt es keine
        let up = (p.y as f32 * 0.004).min(0.4);
        Vec3::new(solid(t, self.seed ^ 51), solid(t, self.seed ^ 52), solid(h, self.seed ^ 53) - up)
    }
    /// `lo`: untere Ecke des Stücks
    pub fn open(&self, lo: IVec3) -> Option<Hollow> {
        if !self.any() {
            return None;
        }
        let (wide, hall) = self.limits();
        let one = |k: i32| IVec3::new(k % SIDE, k / (SIDE * SIDE), k / SIDE % SIDE);
        let at = (0..SIDE * SIDE * SIDE).map(|k| self.sample(lo + one(k) * CELL)).collect();
        Some(Hollow { at, wide, hall })
    }
    /// Dasselbe für eine einzige Stelle
    pub fn is_open(&self, p: IVec3) -> bool {
        let (wide, hall) = self.limits();
        let lo = p.div_euclid(IVec3::splat(CELL)) * CELL;
        let v = blend(|o| self.sample(lo + o * CELL), p - lo);
        is_air(v, wide, hall)
    }
}
impl Hollow {
    /// `p`: Zelle im Stück
    pub fn at(&self, p: IVec3) -> bool {
        let c = p / CELL;
        let of = |o: IVec3| {
            let q = c + o;
            self.at[(q.x + q.z * SIDE + q.y * SIDE * SIDE) as usize]
        };
        is_air(blend(of, p - c * CELL), self.wide, self.hall)
    }
}
fn is_air(v: Vec3, wide: f32, hall: f32) -> bool {
    v.x * v.x + v.y * v.y < wide || v.z > hall
}
/// Zwischen den acht Ecken eines Felds. `p`: Schritte darin
fn blend(of: impl Fn(IVec3) -> Vec3, p: IVec3) -> Vec3 {
    let f = p.as_vec3() / CELL as f32;
    let line = |y: i32, z: i32| of(IVec3::new(0, y, z)).lerp(of(IVec3::new(1, y, z)), f.x);
    let face = |z: i32| line(0, z).lerp(line(1, z), f.y);
    face(0).lerp(face(1), f.z)
}

//! Glieder der Puppe: gedrechselte Ellipsoide, jedes an einem Knochen.
use super::{
    super::mesh::{close, grid, vert},
    skeleton::{Marks, Skeleton},
};
use glam::{Vec2, Vec3};
use skald_asset::{RawMesh, Vertex, oct_encode};
use std::f32::consts::TAU;

/// `kit`: in Trikot, Hose, Stutzen und Schuhen, sonst überall Holz
pub fn body(m: &mut RawMesh, s: &Skeleton, k: &Marks, kit: bool) {
    Limbs { m, s, end: "", flip: Vec3::ONE, kit }.trunk();
    for (end, x) in [("_l", -1.0), ("_r", 1.0)] {
        let mut side = Limbs { m, s, end, flip: Vec3::new(x, 1.0, 1.0), kit };
        side.arm(k);
        side.leg(k);
    }
}
/// Baut die Glieder einer Körperseite oder des Rumpfs
struct Limbs<'a> {
    m: &'a mut RawMesh,
    s: &'a Skeleton,
    /// Endung der Knochennamen
    end: &'a str,
    /// Spiegelt die Seite
    flip: Vec3,
    kit: bool,
}
/// Was über diesem Glied getragen wird
fn worn(bone: &str) -> Option<&'static str> {
    Some(match bone {
        "spine" | "chest" | "arm" => "shirt",
        "hips" | "leg" => "shorts",
        "shin" => "socks",
        "foot" | "toe" => "boots",
        _ => return None,
    })
}
impl Limbs<'_> {
    /// Ellipsoid zwischen zwei Punkten, `bulge` verschiebt die dickste Stelle
    fn add(&mut self, mat: &str, bone: &str, a: Vec3, b: Vec3, wide: Vec2, bulge: f32) {
        let cloth = if self.kit { worn(bone) } else { None };
        // Stoff trägt ein wenig auf
        let (mat, wide) = cloth.map_or((mat, wide), |c| (c, wide * 1.09 + 0.004));
        let (a, b) = (a * self.flip, b * self.flip);
        let (axis, mid) = ((b - a).normalize(), (a + b) * 0.5);
        let side = if axis.y.abs() > 0.5 { (Vec3::X - axis * axis.x).normalize() } else { Vec3::Y };
        let (front, half) = (axis.cross(side), a.distance(b) * 0.5);
        let from = grid(self.m, mat, 28, 22, true, |u, t| {
            let ((s, c), (sp, cp)) = ((u * TAU).sin_cos(), ((t - 0.5) * TAU * 0.5).sin_cos());
            // Etwas voller als eine Ellipse, damit es gedrechselt aussieht
            let r = cp.max(0.0).powf(0.72) * (1.0 + bulge * sp);
            let p = mid + axis * sp * half + (side * c * wide.x + front * s * wide.y) * r;
            Vertex { uv: (oct_encode(axis) + 3.0).to_array(), ..vert(p, axis, [1.0, 0.0, 0.5, 0.0]) }
        });
        close(self.m, from);
        self.s.hang(self.m, &format!("{bone}{}", self.end));
    }
    fn trunk(&mut self) {
        let (v, w) = (Vec3::new, Vec2::new);
        self.add("wood", "hips", v(0.0, 0.86, 0.0), v(0.0, 1.06, 0.005), w(0.150, 0.108), -0.12);
        self.add("joint", "spine", v(0.0, 1.00, 0.005), v(0.0, 1.22, 0.012), w(0.098, 0.080), 0.0);
        self.add("wood", "chest", v(0.0, 1.13, 0.012), v(0.0, 1.51, 0.022), w(0.163, 0.112), 0.22);
        self.add("joint", "neck", v(0.0, 1.45, 0.025), v(0.0, 1.62, 0.010), w(0.044, 0.044), 0.0);
        self.add("wood", "head", v(0.0, 1.565, -0.012), v(0.0, 1.815, 0.012), w(0.082, 0.098), 0.18);
    }
    fn arm(&mut self, k: &Marks) {
        let (w, d, sh, el, wrist) = (Vec2::new, k.down, k.shoulder, k.elbow, k.wrist);
        self.add("joint", "arm", sh - d * 0.055, sh + d * 0.055, w(0.056, 0.056), 0.0);
        self.add("wood", "arm", sh + d * 0.03, el - d * 0.018, w(0.047, 0.050), -0.12);
        self.add("joint", "fore", el - d * 0.036, el + d * 0.036, w(0.036, 0.036), 0.0);
        self.add("wood", "fore", el + d * 0.016, wrist - d * 0.010, w(0.039, 0.043), -0.22);
        self.add("joint", "hand", wrist - d * 0.024, wrist + d * 0.024, w(0.024, 0.024), 0.0);
        self.add("wood", "hand", wrist + d * 0.004, wrist + d * 0.105, w(0.024, 0.041), 0.05);
        self.add("wood", "fingers", wrist + d * 0.085, wrist + d * 0.185, w(0.017, 0.036), -0.2);
    }
    fn leg(&mut self, k: &Marks) {
        let (v, w, hip, knee, foot) = (Vec3::new, Vec2::new, k.hip, k.knee, k.foot);
        self.add("joint", "leg", hip + Vec3::Y * 0.065, hip - Vec3::Y * 0.065, w(0.066, 0.066), 0.0);
        self.add("wood", "leg", hip - Vec3::Y * 0.03, knee + Vec3::Y * 0.020, w(0.076, 0.080), -0.20);
        self.add("joint", "shin", knee + Vec3::Y * 0.048, knee - Vec3::Y * 0.048, w(0.048, 0.048), 0.0);
        self.add("wood", "shin", knee - Vec3::Y * 0.020, foot + Vec3::Y * 0.022, w(0.050, 0.056), -0.22);
        self.add("joint", "foot", foot + Vec3::Y * 0.034, foot - Vec3::Y * 0.034, w(0.034, 0.034), 0.0);
        self.add("wood", "foot", v(0.106, 0.042, 0.085), v(0.110, 0.034, -0.135), w(0.037, 0.045), 0.1);
        self.add("wood", "toe", v(0.110, 0.030, -0.095), v(0.112, 0.028, -0.185), w(0.026, 0.041), 0.0);
    }
}

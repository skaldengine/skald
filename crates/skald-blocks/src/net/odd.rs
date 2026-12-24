//! Was seine Zelle nicht ausfüllt: halbe Stufen, Gras aus zwei gekreuzten Blättern, Fackeln.
use super::{Quad, Work, frame, quad};
use crate::{
    cell::{SIDES, place},
    desc::ShapeDesc,
    noise::Dice,
};
use glam::{IVec3, Vec2, Vec3};

/// Halbe Breite und Höhe eines Stabs
const POST: (f32, f32) = (1.0 / 16.0, 0.62);

impl Work<'_> {
    pub(super) fn odd(&self, out: &mut Vec<Quad>) {
        let is = |s: ShapeDesc| matches!(s, ShapeDesc::Slab | ShapeDesc::Cross | ShapeDesc::Post);
        if !self.has(|k| is(k.shape)) {
            return;
        }
        for p in (0..crate::cell::CELLS).map(place) {
            let k = self.kind(p);
            match k.shape {
                ShapeDesc::Slab => {
                    let hidden = |s: usize| s != 3 && self.hides(p + SIDES[s]);
                    block(p.as_vec3(), p.as_vec3() + Vec3::new(1.0, 0.5, 1.0), k.faces, hidden, out);
                }
                ShapeDesc::Post => {
                    let mid = p.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
                    let half = Vec3::new(POST.0, 0.0, POST.0);
                    block(mid - half, mid + half + Vec3::Y * POST.1, k.faces, |s| s == 2, out);
                }
                ShapeDesc::Cross => self.cross(p, k.faces[0], out),
                _ => {}
            }
        }
    }
    /// Zwei Blätter über Kreuz, jedes von beiden Seiten. Jedes steht etwas anders, sonst sieht eine Wiese gepflanzt aus
    fn cross(&self, p: IVec3, material: u16, out: &mut Vec<Quad>) {
        let mut dice = Dice::new(self.p.key.lo() + p, 5);
        let shift = Vec3::new(dice.next() - 0.5, 0.0, dice.next() - 0.5) * 0.3;
        let tall = 0.85 + dice.next() * 0.3;
        let mid = p.as_vec3() + Vec3::new(0.5, 0.0, 0.5) + shift;
        for (x, z) in [(0.38, 0.38), (0.38, -0.38), (-0.38, -0.38), (-0.38, 0.38)] {
            let half = Vec3::new(x, 0.0, z);
            let at = [mid - half + Vec3::Y * tall, mid - half, mid + half, mid + half + Vec3::Y * tall];
            let face = half.cross(Vec3::Y).normalize();
            // Nach oben geneigt: Ein Halm steht im selben Licht wie der Boden um ihn
            let normal = (face * 0.35 + Vec3::Y).normalize();
            let uv = [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X];
            out.push(Quad { at, normal, uv, open: [255, 190, 190, 255], material, side: 6 });
        }
    }
}
/// Ein Kasten von `lo` bis `hi`
fn block(lo: Vec3, hi: Vec3, faces: [u16; 3], hidden: impl Fn(usize) -> bool, out: &mut Vec<Quad>) {
    for side in (0..6).filter(|s| !hidden(*s)) {
        let (r, d) = frame(side);
        let (r, d, n) = (r.as_vec3(), d.as_vec3(), SIDES[side].as_vec3());
        let size = hi - lo;
        // Ecke, an der beide Richtungen beginnen
        let from = |v: Vec3| (-v).max(Vec3::ZERO) * size;
        let at = lo + n.max(Vec3::ZERO) * size + from(r) + from(d);
        out.push(quad(at, r * size, d * size, side, faces[[0, 0, 2, 1, 0, 0][side]], [255; 4]));
    }
}

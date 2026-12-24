//! Volle Blöcke und halbe: Schicht für Schicht in sechs Richtungen, und in jeder so große Vierecke wie möglich.
use super::{DARK, Quad, Work, frame, quad, within};
use crate::{
    cell::{EDGE, SIDES},
    desc::ShapeDesc,
};
use glam::IVec3;

const N: usize = EDGE as usize;
/// So tief reicht die Wand am Rand eines Stücks unter den Boden, in Zellen. Steht nebenan eine andere Stufe, liegt der
/// Boden dort etwas höher oder tiefer, und man sähe durch den Spalt
const SKIRT: i32 = 3;

/// Was eine Zelle in dieser Richtung zeigt. Gleiches darf zusammen
#[derive(Clone, Copy, PartialEq, Eq)]
struct Face {
    material: u16,
    /// Oben links, oben rechts, unten rechts, unten links
    open: [u8; 4],
}
impl Work<'_> {
    pub(super) fn planes(&self, out: &mut Vec<Quad>) {
        let mut mask = vec![None; N * N];
        for side in 0..6 {
            let (r, d) = frame(side);
            let n = SIDES[side];
            for depth in 0..EDGE {
                let base = start(n * n * depth, r, d);
                let mut any = false;
                for (k, m) in mask.iter_mut().enumerate() {
                    *m = self.face(base + r * (k % N) as i32 + d * (k / N) as i32, side, (n, r, d));
                    any |= m.is_some();
                }
                if any {
                    self.merge(&mut mask, base, side, out);
                }
            }
        }
    }
    fn face(&self, p: IVec3, side: usize, (n, r, d): (IVec3, IVec3, IVec3)) -> Option<Face> {
        let k = self.kind(p);
        // In der Ferne ist auch eine halbe Stufe ein ganzer Block
        let full = k.shape == ShapeDesc::Cube || !self.fine && k.shape == ShapeDesc::Slab;
        if !full || self.p.get(p).is_air() {
            return None;
        }
        let q = p + n;
        let beside = self.kind(q);
        let covered = beside.hides || !k.hides && self.p.get(q).kind() == self.p.get(p).kind();
        if covered && !(side != 2 && side != 3 && beside.hides && self.skirt(p, q)) {
            return None;
        }
        // An den Ecken zählen die drei Nachbarn in der Schicht davor
        let up = |o: IVec3| self.hides(q + o) as usize;
        let one = |a: IVec3, b: IVec3| {
            let (x, y) = (up(a), up(b));
            DARK[if x + y == 2 { 3 } else { x + y + up(a + b) }]
        };
        let open = [one(-r, -d), one(r, -d), one(r, d), one(-r, d)];
        Some(Face { material: k.faces[[0, 0, 2, 1, 0, 0][side]], open })
    }
    /// Steht an diesem Rand knapp darüber etwas offen?
    fn skirt(&self, p: IVec3, q: IVec3) -> bool {
        !within(q) && (1..=SKIRT).map(|y| p + IVec3::Y * y).any(|o| !self.hides(o.min(TOP)))
    }
    fn merge(&self, mask: &mut [Option<Face>], base: IVec3, side: usize, out: &mut Vec<Quad>) {
        let (r, d) = frame(side);
        for k in 0..N * N {
            let Some(f) = mask[k] else { continue };
            let (x, y) = (k % N, k / N);
            // Nur wo sich die Helligkeit in dieser Richtung nicht ändert, sieht ein großes Viereck aus wie viele kleine
            let [a, b, c, e] = f.open;
            let (long, tall) = (a == b && c == e, a == e && b == c);
            let mut w = 1;
            while long && x + w < N && mask[k + w] == Some(f) {
                w += 1;
            }
            let mut h = 1;
            while tall && y + h < N && mask[k + h * N..][..w].iter().all(|m| *m == Some(f)) {
                h += 1;
            }
            for j in 0..h {
                mask[k + j * N..][..w].fill(None);
            }
            let at = corner(base + r * x as i32 + d * y as i32, side).as_vec3() * self.size;
            let (right, down) = (r.as_vec3() * w as f32 * self.size, d.as_vec3() * h as f32 * self.size);
            out.push(quad(at, right, down, side, f.material, f.open));
        }
    }
}
/// Höchste Stelle, die ein Stück noch kennt
const TOP: IVec3 = IVec3::new(i32::MAX, EDGE, i32::MAX);

/// Erste Zelle einer Schicht: oben links, von vorn gesehen
fn start(depth: IVec3, r: IVec3, d: IVec3) -> IVec3 {
    let far = |v: IVec3| if v.min_element() < 0 { -v * (EDGE - 1) } else { IVec3::ZERO };
    depth + far(r) + far(d)
}
/// Ecke oben links auf der Außenseite einer Zelle, in Zellen
fn corner(p: IVec3, side: usize) -> IVec3 {
    let (r, d) = frame(side);
    // Läuft eine Richtung abwärts, beginnt sie am oberen Ende
    let far = |v: IVec3| if v.min_element() < 0 { -v } else { IVec3::ZERO };
    p + SIDES[side].max(IVec3::ZERO) + far(r) + far(d)
}

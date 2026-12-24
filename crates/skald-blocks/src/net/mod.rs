//! Netze der Stücke: Flächen, die gleich aussehen und nebeneinanderliegen, werden eine. In den Ecken, wo Blöcke
//! aneinanderstoßen, wird es dunkler.
mod odd;
mod plane;
mod ring;
mod water;

pub use ring::{Known, Ring};

use crate::{
    cell::{Cell, EDGE, SIDES, place},
    desc::ShapeDesc,
    stand::{Piece, Stand},
};
use glam::{IVec3, Vec2, Vec3};

/// Ein Viereck. Seine Ecken laufen gegen den Uhrzeiger, von vorn gesehen, und stehen ab der unteren Ecke des Stücks
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quad {
    pub at: [Vec3; 4],
    pub normal: Vec3,
    /// In Metern, nach unten wachsend wie in einem Bild
    pub uv: [Vec2; 4],
    /// Wie offen jede Ecke liegt, 255 = ganz frei
    pub open: [u8; 4],
    /// Nummer in [`crate::Stock::materials`]
    pub material: u16,
    /// Seite nach [`SIDES`], 6 = schräg
    pub side: u8,
}
/// Alles, was von einem Stück zu sehen ist
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Net {
    /// Nach Material geordnet, darin nach Seiten
    pub quads: Vec<Quad>,
    /// Blöcke, die leuchten, nur auf der feinsten Stufe
    pub lamps: Vec<(IVec3, Cell)>,
}

/// So hell bleibt eine Ecke, an der keiner, einer, zwei oder drei Nachbarn stehen
const DARK: [u8; 4] = [255, 214, 176, 132];

/// Netz eines Stücks. Leer, wenn nichts davon zu sehen ist
pub fn net(s: &Stand, key: crate::Key) -> Net {
    let mut out = Net::default();
    let Some(p) = Piece::new(s, key) else { return out };
    let w = Work { stand: s, p: &p, size: key.step() as f32, fine: key.level == 0 };
    w.planes(&mut out.quads);
    if w.has(|k| k.shape == ShapeDesc::Liquid) {
        w.water(&mut out.quads);
    }
    if key.level == 0 {
        w.odd(&mut out.quads);
        out.lamps = w.lamps();
    }
    out.quads.sort_by_key(|q| (q.material, q.side));
    out
}

struct Work<'a> {
    stand: &'a Stand,
    p: &'a Piece,
    /// Meter je Zelle
    size: f32,
    fine: bool,
}
impl Work<'_> {
    fn kind(&self, p: IVec3) -> &crate::Kind {
        self.stand.maker.stock.kind(self.p.get(p))
    }
    fn hides(&self, p: IVec3) -> bool {
        self.kind(p).hides
    }
    /// Gibt es so eine Art überhaupt?
    fn has(&self, is: impl Fn(&crate::Kind) -> bool) -> bool {
        self.stand.maker.stock.kinds.iter().any(is)
    }
    fn lamps(&self) -> Vec<(IVec3, Cell)> {
        if !self.has(|k| k.desc.light.is_some()) {
            return vec![];
        }
        let lo = self.p.key.lo();
        (0..crate::cell::CELLS)
            .map(place)
            .filter(|q| self.kind(*q).desc.light.is_some())
            // Was rundum eingemauert ist, leuchtet niemandem
            .filter(|q| SIDES.iter().any(|s| !self.hides(*q + *s)))
            .map(|q| (lo + q, self.p.get(q)))
            .collect()
    }
}
/// Zwei Richtungen in der Fläche einer Seite: nach rechts und nach unten im Bild, von vorn gesehen
fn frame(side: usize) -> (IVec3, IVec3) {
    match side {
        0 => (IVec3::Z, IVec3::NEG_Y),
        1 => (IVec3::NEG_Z, IVec3::NEG_Y),
        2 => (IVec3::X, IVec3::NEG_Z),
        3 => (IVec3::X, IVec3::Z),
        4 => (IVec3::NEG_X, IVec3::NEG_Y),
        _ => (IVec3::X, IVec3::NEG_Y),
    }
}
/// Viereck aus seiner Ecke oben links, dem Weg nach rechts und dem nach unten. `open`: oben links, oben rechts, unten
/// rechts, unten links
fn quad(at: Vec3, right: Vec3, down: Vec3, side: usize, material: u16, open: [u8; 4]) -> Quad {
    let (n, (r, d)) = (SIDES[side].as_vec3(), frame(side));
    // Ein Haar größer: Wo eine lange Kante auf zwei kurze trifft, blitzte sonst der Himmel durch
    let (a, b) = (right.normalize_or_zero() * HAIR, down.normalize_or_zero() * HAIR);
    let c = [at - a - b, at + right + a - b, at + right + down + a + b, at + down - a + b];
    let uv = c.map(|p| Vec2::new(p.dot(r.as_vec3()), p.dot(d.as_vec3())));
    // Gegen den Uhrzeiger: oben links, unten links, unten rechts, oben rechts
    let turn = |v: [Vec3; 4]| [v[0], v[3], v[2], v[1]];
    let mut q = Quad {
        at: turn(c),
        normal: n,
        uv: [uv[0], uv[3], uv[2], uv[1]],
        open: [open[0], open[3], open[2], open[1]],
        material,
        side: side as u8,
    };
    // Die Teilung läuft durch die beiden helleren Ecken, sonst zieht sich ein Schatten schräg über den Block
    if q.open[0] as u32 + (q.open[2] as u32) < q.open[1] as u32 + q.open[3] as u32 {
        q.at.rotate_left(1);
        q.uv.rotate_left(1);
        q.open.rotate_left(1);
    }
    q
}
const HAIR: f32 = 0.0006;

/// Liegt diese Zelle im Stück?
fn within(p: IVec3) -> bool {
    p.min_element() >= 0 && p.max_element() < EDGE
}

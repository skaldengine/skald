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

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quad {
    pub at: [Vec3; 4],
    pub normal: Vec3,
    pub uv: [Vec2; 4],
    pub open: [u8; 4],
    pub material: u16,
    pub side: u8,
}
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Net {
    pub quads: Vec<Quad>,
    pub lamps: Vec<(IVec3, Cell)>,
}

const DARK: [u8; 4] = [255, 214, 176, 132];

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
            .filter(|q| SIDES.iter().any(|s| !self.hides(*q + *s)))
            .map(|q| (lo + q, self.p.get(q)))
            .collect()
    }
}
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
fn quad(at: Vec3, right: Vec3, down: Vec3, side: usize, material: u16, open: [u8; 4]) -> Quad {
    let (n, (r, d)) = (SIDES[side].as_vec3(), frame(side));
    let (a, b) = (right.normalize_or_zero() * HAIR, down.normalize_or_zero() * HAIR);
    let c = [at - a - b, at + right + a - b, at + right + down + a + b, at + down - a + b];
    let uv = c.map(|p| Vec2::new(p.dot(r.as_vec3()), p.dot(d.as_vec3())));
    let turn = |v: [Vec3; 4]| [v[0], v[3], v[2], v[1]];
    let mut q = Quad {
        at: turn(c),
        normal: n,
        uv: [uv[0], uv[3], uv[2], uv[1]],
        open: [open[0], open[3], open[2], open[1]],
        material,
        side: side as u8,
    };
    if q.open[0] as u32 + (q.open[2] as u32) < q.open[1] as u32 + q.open[3] as u32 {
        q.at.rotate_left(1);
        q.uv.rotate_left(1);
        q.open.rotate_left(1);
    }
    q
}
const HAIR: f32 = 0.0006;

fn within(p: IVec3) -> bool {
    p.min_element() >= 0 && p.max_element() < EDGE
}

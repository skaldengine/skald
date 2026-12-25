use super::{Ctx, Lip, Me, hang::Hang, rope::Swing, rungs::Rungs, squeeze::Squeeze, swim::Swim, wall::Wall, way::Way};
use crate::anim::Rock;
use glam::Vec3;

pub enum Go {
    Walk(Vec3),
    Fall(Vec3),
    Jump(Vec3),
    Way(Box<Way>),
    Hang(Lip),
    Wall(Wall),
    Ladder(Rungs),
    Rope(Swing),
    Swim(Swim),
    Squeeze(Squeeze),
}
impl Go {
    pub fn grapple(me: &Me, rope: u32, cx: &Ctx) -> Option<Self> {
        Swing::grapple(me, rope, cx).map(Go::Rope)
    }
}
#[derive(Clone)]
pub enum Mode {
    Foot,
    Way(Box<Way>),
    Hang(Hang),
    Wall(Wall),
    Ladder(Rungs),
    Rope(Swing),
    Swim(Swim),
    Squeeze(Squeeze),
}
impl Mode {
    pub fn ride(&self, at: Vec3, cx: &Ctx) -> Vec3 {
        match self {
            Mode::Way(w) => cx.ride(w.on, at),
            Mode::Hang(h) => cx.ride(h.lip.id, at),
            Mode::Wall(w) => cx.ride(w.id, at),
            Mode::Ladder(r) => r.ride,
            _ => Vec3::ZERO,
        }
    }
    pub fn on(&self) -> u32 {
        match self {
            Mode::Way(w) => w.on,
            Mode::Hang(h) => h.lip.id,
            Mode::Wall(w) => w.id,
            _ => 0,
        }
    }
    pub fn floor(&self) -> f32 {
        match self {
            Mode::Way(w) => w.floor,
            Mode::Swim(s) => s.floor,
            _ => f32::MIN,
        }
    }
    pub fn rock(&self) -> Sides {
        let one = match self {
            Mode::Way(w) => w.rock,
            Mode::Hang(h) => return Sides(h.side.map(|l| Some(l.rock(9.0))), false),
            Mode::Wall(w) => Some(Rock { p: w.plane.p, n: w.plane.n, top: 1e9, deep: 9.0 }),
            Mode::Rope(r) => r.rock(),
            Mode::Swim(s) => s.front,
            Mode::Squeeze(q) => q.rock(),
            _ => None,
        };
        Sides([one; 2], matches!(self, Mode::Squeeze(_)))
    }
    pub fn name(&self) -> &'static str {
        match self {
            Mode::Foot => "foot",
            Mode::Way(w) => w.name,
            Mode::Hang(_) => "hang",
            Mode::Wall(_) => "climb",
            Mode::Ladder(_) => "ladder",
            Mode::Rope(r) if r.braced() => "rappel",
            Mode::Rope(_) => "rope",
            Mode::Swim(s) if s.under => "dive",
            Mode::Swim(_) => "swim",
            Mode::Squeeze(_) => "squeeze",
        }
    }
}
pub struct Sides([Option<Rock>; 2], bool);
impl Sides {
    pub fn near(self, me: &Me, cx: &Ctx) -> [Option<Rock>; 4] {
        std::array::from_fn(|k| {
            let r = self.0[k % 2]?;
            let at = me.pos + me.bend[k];
            if r.deep < 2.0 || at.y > r.top {
                return Some(r);
            }
            let out = if self.1 { (me.pos - at).dot(r.n).max(0.0) } else { 0.32 * me.s };
            let feel = |at: Vec3| {
                let h = cx.feel.ray(at + r.n * out, -r.n, 0.6 * me.s);
                h.map_or(0.0, |h| (h.pos - r.p).dot(r.n)).clamp(-0.04 * me.s, 0.26 * me.s)
            };
            let mut more = feel(at);
            if self.1 {
                more = more.max(feel(at + me.vel * 0.12)).max(feel(at + me.vel * 0.25));
            }
            Some(Rock { p: r.p + r.n * more, ..r })
        })
    }
}

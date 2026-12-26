use super::{casters::Caster, gpu::SightGpu, lists::SIGHTS};
use crate::lamps::LightGpu;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec3, Vec4};

pub const FACES: usize = 6;
pub const IMAGES: usize = FACES + 1;
const BARE: u32 = 512;
const KEYED: u32 = 2048;
const CHANNELS: u32 = 255;
const SPOT: u32 = 1;
const RECT: u32 = 2;
const DISC: u32 = 3;
const MESH: u32 = 5;
const BOTH: u32 = 256;
const WIDEST: f32 = 0.6;
const KEEPS: f32 = 1.6;
const PAGES_REST: u64 = 30;
const FINE: f32 = 0.75;
const SPARE: f32 = 8.0;
const SPARE_WIDE: f32 = 36.0;
const BROAD: f32 = 0.08;
const BESIDE: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub pos: Vec3,
    pub axes: Mat3,
    pub near: f32,
    pub range: f32,
    pub open: f32,
    pub wide: f32,
    pub faces: u8,
    pub size: u32,
}
impl Look {
    pub fn new(l: &LightGpu, size: u32) -> Self {
        let own = if l.kind == MESH { l.size[1] * 1.05 } else { l.radius * 1.2 };
        let near = own.max(0.03).max(l.gap).min(l.range * 0.5);
        let (pos, dir) = (Vec3::from(l.pos), Vec3::from(l.dir).normalize_or(Vec3::NEG_Y));
        let side = Vec3::from(l.side).reject_from_normalized(dir);
        let side = side.try_normalize().unwrap_or_else(|| dir.any_orthonormal_vector());
        let (cone, flat) = (l.cone > -1.5, l.kind == RECT || l.kind == DISC);
        let (axes, range, wide) = (Mat3::IDENTITY, l.range, l.radius);
        let mut o = Self { pos, axes, near, range, open: 1.0, wide, faces: 0b11_1111, size };
        if cone || flat {
            o.axes = Mat3::from_cols(side, dir.cross(side), dir);
            if l.cone > WIDEST && l.kind <= SPOT {
                (o.faces, o.size) = (0b100_0000, size * 2);
                o.open = (1.0 / (l.cone * l.cone) - 1.0).sqrt().max(0.02);
            } else if (l.cone > 0.0 || flat && !cone) && l.flags & BOTH == 0 {
                o.faces = 0b01_1111;
            }
        }
        let spare = if wide > BROAD { SPARE_WIDE } else { SPARE };
        o.open *= 1.0 + spare / o.size as f32;
        o
    }
    pub fn all(&self) -> impl Iterator<Item = usize> + use<> {
        let faces = self.faces;
        (0..IMAGES).filter(move |k| faces >> k & 1 != 0)
    }
    pub fn count(&self) -> usize {
        self.faces.count_ones() as usize
    }
    pub fn turned(&self, face: usize) -> Mat3 {
        let [x, y, z] = self.axes.to_cols_array_2d().map(Vec3::from);
        match face {
            0 => Mat3::from_cols(y, z, x),
            1 => Mat3::from_cols(y, z, -x),
            2 => Mat3::from_cols(z, x, y),
            3 => Mat3::from_cols(z, x, -y),
            5 => Mat3::from_cols(x, y, -z),
            _ => Mat3::from_cols(x, y, z),
        }
    }
    pub fn sight(&self, face: usize, rough: f32) -> SightGpu {
        let t = self.turned(face);
        let row = |v: Vec3| v.extend(-v.dot(self.pos));
        let [x, y, z] = [t.x_axis, t.y_axis, t.z_axis].map(row);
        let vp = Mat4::from_cols(x / self.open, y / self.open, Vec4::W * self.near, z).transpose();
        let wall = |side: Vec3| row((t.z_axis * self.open + side).normalize()).to_array();
        let spread = 2.0 * self.open / self.size as f32 * FINE * rough;
        SightGpu {
            vp: vp.to_cols_array(),
            sides: [wall(t.x_axis), wall(-t.x_axis), wall(t.y_axis), wall(-t.y_axis), z.to_array()],
            to_light: self.pos.extend(self.range).to_array(),
            texel: spread * 0.5,
            spread,
            corner: [0; 2],
        }
    }
    pub fn meets(&self, mid: Vec3, r: f32) -> bool {
        let d = mid - self.pos;
        let far = d.length();
        if far >= self.range + r {
            return false;
        }
        if self.faces != 0b100_0000 || far <= r {
            return true;
        }
        let along = d.dot(self.axes.z_axis);
        let aside = (far * far - along * along).max(0.0).sqrt();
        let c = 1.0 / (1.0 + 2.0 * self.open * self.open).sqrt();
        aside * c - along * (1.0 - c * c).max(0.0).sqrt() <= r
    }
    pub fn wider_than(&self, xform: &Mat4, [min, max]: [Vec3; 2]) -> bool {
        let grown = Vec3::from_array([xform.x_axis, xform.y_axis, xform.z_axis].map(|a| a.truncate().length()));
        let mut half = ((max - min) * 0.5 * grown).to_array();
        half.sort_unstable_by(f32::total_cmp);
        if half[1] >= self.wide {
            return false;
        }
        let here = xform.inverse().transform_point3(self.pos);
        ((here - here.clamp(min, max)) * grown).length() < self.wide * BESIDE
    }
    pub fn half_shadow(&self) -> f32 {
        self.wide * self.size as f32 / (2.0 * self.open * self.near)
    }
    fn mark(&self) -> u64 {
        let t = self.axes.to_cols_array();
        let all = self.pos.to_array().into_iter().chain(t).chain([self.near, self.range, self.open]);
        all.fold(self.faces as u64, |h, n| mix(h, n.to_bits() as u64))
    }
}
fn mix(h: u64, n: u64) -> u64 {
    (h ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(29)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LampMapGpu {
    side: [f32; 3],
    near: f32,
    up: [f32; 3],
    open: f32,
    dir: [f32; 3],
    size: f32,
    pos: [f32; 3],
    one: u32,
    faces: [u32; 6],
    wide: f32,
    pad: u32,
}

pub struct Holder {
    pub slot: u32,
    pub look: Look,
    shown: Option<Look>,
    mark: u64,
    drawn: u64,
    arrived: u64,
    pub rough: f32,
}
#[derive(Default)]
pub struct LampShadows {
    pub all: Vec<Option<Holder>>,
}
impl LampShadows {
    pub fn forget(&mut self) {
        self.all.iter_mut().for_each(|h| *h = None);
    }
    pub fn choose(&mut self, lamps: &[LightGpu], eye: Vec3, (most, size): (usize, u32)) {
        self.all.resize_with(most, || None);
        let held = |s: u32| self.all.iter().flatten().any(|h| h.slot == s);
        let mut worth: Vec<(f32, u32)> = vec![];
        for (slot, l) in (0..).zip(lamps) {
            let bright = l.color.iter().fold(0.0f32, |a, b| a.max(*b));
            if bright <= 0.0 || l.flags & (BARE | KEYED) != 0 || l.flags & CHANNELS == 0 {
                continue;
            }
            let d = Vec3::from(l.pos).distance(eye);
            let near = bright / (4.0 + d * d);
            worth.push((if held(slot) { near * KEEPS } else { near }, slot));
        }
        worth.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        worth.truncate(most);
        for h in &mut self.all {
            if h.as_ref().is_some_and(|h| !worth.iter().any(|w| w.1 == h.slot)) {
                *h = None;
            }
        }
        for (_, slot) in worth {
            let look = Look::new(&lamps[slot as usize], size);
            if let Some(h) = self.all.iter_mut().flatten().find(|h| h.slot == slot) {
                h.look = look;
            } else if let Some(free) = self.all.iter_mut().find(|h| h.is_none()) {
                *free = Some(Holder { slot, look, shown: None, mark: 0, drawn: 0, arrived: 0, rough: 1.0 });
            }
        }
    }
    pub fn near(&self, mid: Vec3, r: f32) -> u32 {
        let meets = |h: &Option<Holder>| h.as_ref().is_some_and(|h| h.look.meets(mid, r)) as u32;
        self.all.iter().enumerate().fold(0, |bits, (k, h)| bits | meets(h) << k)
    }
    pub fn darkened_by(&self, near: u32, xform: &Mat4, bounds: [Vec3; 2]) -> u32 {
        let wider = |h: &Option<Holder>| h.as_ref().is_some_and(|h| h.look.wider_than(xform, bounds));
        (0..).zip(&self.all).filter(|(k, h)| near >> k & 1 != 0 && !wider(h)).fold(0, |bits, (k, _)| bits | 1 << k)
    }
    pub fn due(&mut self, who: &[Caster], (turn, arrived): (u64, u64), (room, rest): (usize, u64)) -> Vec<usize> {
        let mut marks: Vec<(u64, bool)> =
            self.all.iter().map(|h| (h.as_ref().map_or(0, |h| h.look.mark()), false)).collect();
        for c in who {
            let mut bits = c.lamps;
            while bits != 0 {
                let m = &mut marks[bits.trailing_zeros() as usize];
                m.0 = m.0.wrapping_add(c.stamp);
                m.1 |= c.stamp == 0;
                bits &= bits - 1;
            }
        }
        let mut asked = vec![];
        for (k, h) in self.all.iter().enumerate() {
            let Some(h) = h else { continue };
            let age = turn - h.drawn;
            if h.shown.is_some() && age < rest {
                continue;
            }
            let finer = arrived != h.arrived && age >= PAGES_REST;
            if h.shown.is_none() || marks[k].1 || marks[k].0 != h.mark || finer {
                asked.push((h.shown.is_some(), h.drawn, k));
            }
        }
        asked.sort_unstable();
        let mut left = room.min(SIGHTS);
        let mut due = vec![];
        for (.., k) in asked {
            let Some(h) = self.all[k].as_mut().filter(|h| h.look.count() <= left) else { continue };
            left -= h.look.count();
            (h.shown, h.mark, h.drawn, h.arrived) = (Some(h.look), marks[k].0, turn, arrived);
            if marks[k].1 {
                h.mark = 0;
            }
            due.push(k);
        }
        due
    }
    pub fn table(&self, slots: usize, tex: impl Fn(usize, usize) -> u32) -> (Vec<LampMapGpu>, Vec<u32>) {
        let (mut maps, mut of) = (vec![], vec![0; slots.max(1)]);
        for (k, h) in self.all.iter().enumerate() {
            let Some((h, l)) = h.as_ref().and_then(|h| Some((h, h.shown?))) else { continue };
            let Some(at) = of.get_mut(h.slot as usize) else { continue };
            let there = |face: usize| if l.faces >> face & 1 != 0 { tex(k, face) } else { u32::MAX };
            maps.push(LampMapGpu {
                side: l.axes.x_axis.into(),
                near: l.near,
                up: l.axes.y_axis.into(),
                open: l.open,
                dir: l.axes.z_axis.into(),
                size: l.size as f32,
                pos: l.pos.into(),
                one: there(FACES),
                faces: std::array::from_fn(there),
                wide: l.half_shadow(),
                pad: 0,
            });
            *at = maps.len() as u32;
        }
        (maps, of)
    }
}

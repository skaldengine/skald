use super::{
    casters::Caster,
    lists::SIGHTS,
    look::{FACES, IMAGES, Look},
};
use crate::lamps::LightGpu;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

const BARE: u32 = 512;
const KEYED: u32 = 2048;
const CHANNELS: u32 = 255;
const KEEPS: f32 = 1.6;
const PAGES_REST: u64 = 30;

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
    wide: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct LampFaceGpu {
    pos: [f32; 3],
    map: u32,
}
#[derive(Default)]
pub struct Tables {
    pub maps: Vec<LampMapGpu>,
    pub faces: Vec<LampFaceGpu>,
    pub of: Vec<u32>,
}

#[derive(Clone, Copy, Default)]
struct Face {
    pos: Vec3,
    mark: u64,
    drawn: u64,
    arrived: u64,
}
#[derive(Clone, Copy)]
struct Mark {
    sum: u64,
    moves: bool,
}
pub struct Holder {
    pub slot: u32,
    pub look: Look,
    shown: Option<Look>,
    faces: [Face; IMAGES],
    pub rough: f32,
}
impl Holder {
    pub fn draw_again(&mut self, face: usize) {
        self.faces[face].mark = 0;
    }
    fn marks(&self, who: &[Caster], nr: usize) -> [Mark; IMAGES] {
        let mut all = [Mark { sum: 1, moves: false }; IMAGES];
        for c in who.iter().filter(|c| c.lamps >> nr & 1 != 0) {
            let on = self.look.falls_on(c.mid, c.r);
            for (_, m) in all.iter_mut().enumerate().filter(|(face, _)| on >> face & 1 != 0) {
                m.sum = m.sum.wrapping_add(c.stamp);
                m.moves |= c.stamp == 0;
            }
        }
        all
    }
    fn urgency(&self, face: usize, m: Mark, (turn, arrived): (u64, u64)) -> Option<(bool, u64)> {
        let f = &self.faces[face];
        let age = turn - f.drawn;
        let finer = arrived != f.arrived && age >= PAGES_REST;
        (m.moves || m.sum != f.mark || finer || self.look.has_left(f.pos)).then_some((m.moves, age))
    }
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
                *free = Some(Holder { slot, look, shown: None, faces: Default::default(), rough: 1.0 });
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
    pub fn due(&mut self, who: &[Caster], now: (u64, u64), (room, again): (usize, usize)) -> Vec<(usize, usize)> {
        let (mut left, mut again) = (room.min(SIGHTS), again);
        let (mut due, mut asked) = (vec![], vec![]);
        for (k, h) in self.all.iter().enumerate() {
            let Some(h) = h else { continue };
            let marks = h.marks(who, k);
            if h.shown.is_none_or(|s| s.differs(&h.look)) {
                let first = h.look.all().next().unwrap_or(FACES);
                asked.push(((h.shown.is_none(), true, now.0 - h.faces[first].drawn), k, None, marks));
                continue;
            }
            let wants = h.look.all().filter_map(|face| Some((h.urgency(face, marks[face], now)?, face)));
            asked.extend(wants.map(|((moves, age), face)| ((false, moves, age), k, Some(face), marks)));
        }
        asked.sort_by(|a, b| b.0.cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        for ((_, moves, _), k, face, marks) in asked {
            let Some(h) = &mut self.all[k] else { continue };
            let faces: Vec<usize> = face.map_or_else(|| h.look.all().collect(), |f| vec![f]);
            if faces.len() > left || !moves && again == 0 {
                continue;
            }
            left -= faces.len();
            again -= !moves as usize;
            h.shown = Some(h.look);
            for f in faces {
                let mark = if marks[f].moves { 0 } else { marks[f].sum };
                h.faces[f] = Face { pos: h.look.pos, mark, drawn: now.0, arrived: now.1 };
                due.push((k, f));
            }
        }
        due
    }
    pub fn table(&self, slots: usize, tex: impl Fn(usize, usize) -> u32) -> Tables {
        let mut t = Tables { of: vec![0; slots.max(1)], ..Default::default() };
        for (k, h) in self.all.iter().enumerate() {
            let Some((h, l)) = h.as_ref().and_then(|h| Some((h, h.shown?))) else { continue };
            let Some(at) = t.of.get_mut(h.slot as usize) else { continue };
            t.maps.push(LampMapGpu {
                side: l.axes.x_axis.into(),
                near: l.near,
                up: l.axes.y_axis.into(),
                open: l.open,
                dir: l.axes.z_axis.into(),
                size: l.size as f32,
                pos: h.look.pos.into(),
                wide: l.half_shadow(),
            });
            *at = t.maps.len() as u32;
            t.faces.extend(h.faces.iter().enumerate().map(|(face, f)| LampFaceGpu {
                pos: f.pos.into(),
                map: if l.faces >> face & 1 != 0 { tex(k, face) } else { u32::MAX },
            }));
        }
        t
    }
}

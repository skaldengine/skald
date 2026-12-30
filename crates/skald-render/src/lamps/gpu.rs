use super::{Glow, Lamp, Shape};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::f32::consts::PI;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LightGpu {
    pub pos: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
    pub range: f32,
    pub dir: [f32; 3],
    pub cone: f32,
    pub side: [f32; 3],
    pub inner: f32,
    pub size: [f32; 2],
    pub kind: u32,
    pub tex: u32,
    pub patches: u64,
    pub patches_n: u32,
    pub flags: u32,
    pub gap: f32,
    pub fog: f32,
    pub shine: f32,
    pub fresh: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct LampsGpu {
    pub level: [[f32; 4]; 4],
    pub cells: u64,
    pub entries: u64,
    pub shown: u64,
    pub slots: u32,
    pub count: u32,
    pub shown_n: u32,
    pub channels: u32,
    pub first: u32,
    pub hidden_n: u32,
    pub balls: u64,
    pub near: u64,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct PatchGpu {
    pub pos: [f32; 3],
    pub normal: u32,
    pub wide: f32,
}

impl PatchGpu {
    pub fn new(pos: Vec3, n: Vec3, wide: f32) -> Self {
        let e = ((skald_asset::oct_encode(n) * 0.5 + 0.5) * 65535.0).round();
        Self { pos: pos.into(), normal: e.x as u32 | (e.y as u32) << 16, wide }
    }
}

const BOTH: u32 = 256;
const BARE: u32 = 512;
const PROFILE: u32 = 1024;
const HIDDEN: u32 = 4096;

impl LightGpu {
    pub fn new(l: &Lamp, picture: Option<(u32, bool)>) -> Self {
        let [w, h] = l.size.map(|s| (s * 0.5).max(1e-3));
        let (size, area) = match l.shape {
            Shape::Rect => ([w, h], w * h * 4.0),
            Shape::Disc => ([w, w], PI * w * w),
            Shape::Tube => ([w, 0.0], w * 2.0 * l.radius * 2.0),
            _ => ([0.0; 2], PI * l.radius * l.radius),
        };
        let cos = |a: f32| a.clamp(0.0, 179.0).to_radians().cos();
        let flag = |on: bool, f: u32| if on { f } else { 0 };
        Self {
            pos: l.pos.into(),
            radius: if matches!(l.shape, Shape::Rect | Shape::Disc | Shape::Mesh) { 0.0 } else { l.radius },
            color: l.color.max(Vec3::ZERO).into(),
            range: l.range.max(0.01),
            dir: l.dir.into(),
            cone: l.cone.map_or(-2.0, |c| cos(c[1])),
            side: l.side.into(),
            inner: l.cone.map_or(-2.0, |c| cos(c[0].min(c[1]))),
            size,
            kind: l.shape as u32,
            tex: picture.map_or(u32::MAX, |p| p.0),
            patches: 0,
            patches_n: 0,
            flags: l.channels as u32
                | flag(l.both, BOTH)
                | flag(!l.shadow, BARE)
                | flag(picture.is_some_and(|p| p.1), PROFILE),
            gap: l.gap,
            fog: l.fog,
            shine: if l.visible || l.shape == Shape::Mesh { 1.0 / area.max(1e-6) } else { 0.0 },
            fresh: 0.0,
        }
    }
    pub fn since(&mut self, old: Option<&Self>) {
        let Some(o) = old.filter(|o| o.range > 0.0) else { return self.fresh = 1.0 };
        let (a, b) = (Vec3::from(self.color), Vec3::from(o.color));
        let bright = (a - b).length() / a.length().max(b.length()).max(1e-6);
        let moved = Vec3::from(self.pos).distance(o.pos.into()) / (0.02 + 0.02 * self.range);
        let turned = Vec3::from(self.dir).distance(o.dir.into()) * 12.0;
        self.fresh = (bright * 1.5 + moved + turned).min(1.0);
    }
    pub fn reaches_like(&self, o: &Self) -> bool {
        let of = |l: &Self| {
            let widths = [l.radius, l.range, l.cone, l.size[0], l.size[1]];
            (l.pos, l.color, l.dir, widths, l.kind, l.flags & !HIDDEN)
        };
        of(self) == of(o)
    }
    pub fn hidden(&mut self) {
        let [w, h] = self.size;
        let area = match self.kind {
            k if k == Shape::Rect as u32 => w * h * 4.0,
            k if k == Shape::Disc as u32 => PI * w * w,
            _ => w * self.radius * 4.0,
        };
        self.shine = 1.0 / area.max(1e-6);
        self.flags |= HIDDEN;
    }
    pub fn ball(&self) -> [f32; 4] {
        let [x, y, z] = self.pos;
        [x, y, z, (self.size[0].hypot(self.size[1]) + self.radius) * 1.001 + 0.001]
    }
    pub fn mesh(&mut self, g: &Glow, shine: [f32; 3], patches: u64, scale: f32) {
        let area = g.area * scale * scale;
        (0..3).for_each(|i| self.color[i] *= shine[i] * area);
        (self.patches, self.patches_n) = (patches, g.patches.len() as u32);
        self.size = [area / g.patches.len().max(1) as f32, g.radius * scale];
        self.shine = 1.0 / area.max(1e-6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_change_is_noticed() {
        let l = Lamp { shape: Shape::Spot, cone: Some([10.0, 20.0]), ..Default::default() };
        let old = LightGpu::new(&l, None);
        let fresh = |l: Lamp| {
            let mut g = LightGpu::new(&l, None);
            g.since(Some(&old));
            g.fresh
        };
        assert_eq!(fresh(l.clone()), 0.0);
        assert!(fresh(Lamp { color: l.color * 1.1, ..l.clone() }) > 0.05);
        assert!(fresh(Lamp { dir: Vec3::X, ..l.clone() }) == 1.0);
        let reach = |l: Lamp| LightGpu::new(&l, None).reaches_like(&old);
        assert!(reach(l.clone()) && !reach(Lamp { range: l.range * 1.1, ..l.clone() }));
        assert!(!reach(Lamp { pos: Vec3::X, ..l.clone() }) && !reach(Lamp { color: Vec3::X, ..l.clone() }));
        assert!(old.cone < old.inner && old.flags & BARE == 0);
    }
    #[test]
    fn a_hidden_lamp_is_mirrored_as_brightly_as_a_visible_one() {
        for shape in [Shape::Rect, Shape::Disc, Shape::Tube] {
            let l = Lamp { shape, size: [2.0, 0.6], radius: 0.1, visible: false, ..Default::default() };
            let (plain, mut g) = (LightGpu::new(&l, None), LightGpu::new(&l, None));
            let seen = LightGpu::new(&Lamp { visible: true, ..l }, None);
            g.hidden();
            assert!(plain.shine == 0.0 && (g.shine / seen.shine - 1.0).abs() < 1e-5, "{} {}", g.shine, seen.shine);
            assert!(g.reaches_like(&plain) && g.flags & HIDDEN != 0);
        }
    }
    #[test]
    fn the_ball_holds_the_whole_lamp() {
        for shape in [Shape::Point, Shape::Spot, Shape::Rect, Shape::Disc, Shape::Tube] {
            let l = Lamp { shape, size: [2.0, 0.6], radius: 0.1, pos: Vec3::new(3.0, 1.0, -2.0), ..Default::default() };
            let g = LightGpu::new(&l, None);
            let far = match shape {
                Shape::Rect => Vec3::new(1.0, 0.3, 0.0).length(),
                Shape::Disc => 1.0,
                Shape::Tube => 1.1,
                _ => 0.1,
            };
            let ball = g.ball();
            assert_eq!(Vec3::from_slice(&ball), l.pos);
            assert!(ball[3] >= far && ball[3] < far * 1.5 + 0.01, "{far} {}", ball[3]);
        }
    }
    #[test]
    fn layout_matches_the_shader() {
        assert_eq!([size_of::<LightGpu>(), size_of::<LampsGpu>(), size_of::<PatchGpu>()], [112, 128, 20]);
    }
}

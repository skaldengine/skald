use super::gpu::SightGpu;
use crate::lamps::LightGpu;
use glam::{Mat3, Mat4, Vec3, Vec4};

pub const FACES: usize = 6;
pub const IMAGES: usize = FACES + 1;
const SPOT: u32 = 1;
const RECT: u32 = 2;
const DISC: u32 = 3;
const MESH: u32 = 5;
const BOTH: u32 = 256;
const WIDEST: f32 = 0.6;
const FINE: f32 = 0.75;
const SPARE: f32 = 8.0;
const SPARE_WIDE: f32 = 36.0;
const BROAD: f32 = 0.08;
const STEADY: f32 = 0.15;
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
            mid: self.pos.into(),
            reach: 0.0,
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
    pub fn differs(&self, o: &Self) -> bool {
        Self { pos: o.pos, ..*self } != *o
    }
    pub fn has_left(&self, place: Vec3) -> bool {
        self.pos.distance(place) > self.wide * STEADY
    }
    pub fn falls_on(&self, mid: Vec3, r: f32) -> u8 {
        let v = (self.axes.transpose() * (mid - self.pos)).to_array();
        let slack = r * (1.0 + self.open * self.open).sqrt();
        let hit = |face: usize| {
            let (k, way) = (face / 2, if face.is_multiple_of(2) { 1.0 } else { -1.0 });
            let aside = v[(k + 1) % 3].abs().max(v[(k + 2) % 3].abs());
            (v[k] * way * self.open + slack >= aside) as u8
        };
        self.faces & (0..FACES).fold(1 << FACES, |bits, face| bits | hit(face) << face)
    }
}

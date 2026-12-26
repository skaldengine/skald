use glam::{IVec2, Mat4, Vec3, Vec4};
use skald_gpu::Gpu;

pub const MOST: usize = 4;
const MARGIN: f32 = 1.15;
const TOWARDS: f32 = 600.0;
const BELOW: f32 = 2.0;
const DOTS: i32 = 1024;
const DOWN: [f32; 2] = [0.45, 0.75];
const WEAK: u64 = 5 << 30;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lamps {
    pub most: usize,
    pub size: u32,
    pub faces: usize,
    pub again: usize,
    pub triangles: u32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Grade {
    pub reach: &'static [f32],
    pub size: u32,
    pub soft: bool,
    pub triangles: u32,
    pub lamps: Lamps,
}
pub const BASIC: Grade = Grade {
    reach: &[12.0, 48.0, 192.0],
    size: 1024,
    soft: false,
    triangles: 150_000,
    lamps: Lamps { most: 4, size: 256, faces: 8, again: 3, triangles: 50_000 },
};
pub const MODEST: Grade = Grade {
    reach: &[10.0, 35.0, 120.0, 420.0],
    size: 2048,
    soft: true,
    triangles: 800_000,
    lamps: Lamps { most: 24, size: 340, faces: 12, again: 12, triangles: 250_000 },
};
impl Grade {
    pub fn of(gpu: &Gpu) -> Self {
        if gpu.limits.built_in || gpu.limits.vram < WEAK { BASIC } else { MODEST }
    }
}

pub fn heart(eye: Vec3, look: Vec3, reach: f32) -> Vec3 {
    let down = ((-look.y - DOWN[0]) / (DOWN[1] - DOWN[0])).clamp(0.0, 1.0);
    eye + look * reach * down
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fit {
    pub sun: Vec3,
    right: Vec3,
    up: Vec3,
    mid: Vec3,
    half: f32,
    pub reach: f32,
    pub texel: f32,
}
impl Fit {
    pub fn new(sun: Vec3, eye: Vec3, way: Vec3, reach: f32, size: u32) -> Self {
        let side = if sun.y.abs() < 0.99 { Vec3::Y } else { Vec3::X };
        let right = side.cross(sun).normalize();
        let up = sun.cross(right);
        let half = reach * MARGIN;
        let texel = half * 2.0 / size as f32;
        let ahead = eye + way.normalize_or_zero() * (half - reach) * 0.8;
        let snapped = |axis: Vec3| (ahead.dot(axis) / texel).round() * texel;
        Self { sun, right, up, mid: Vec3::new(snapped(right), snapped(up), eye.dot(sun)), half, reach, texel }
    }
    fn seen(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.dot(self.right), p.dot(self.up), p.dot(self.sun)) - self.mid
    }
    pub fn holds(&self, eye: Vec3) -> bool {
        let d = self.seen(eye);
        let room = self.half - self.reach;
        d.x.abs().max(d.y.abs()) <= room && d.z >= -(BELOW - 1.0) * self.reach && d.z <= TOWARDS * 0.5
    }
    pub fn turned(&self, sun: Vec3) -> f32 {
        self.sun.distance(sun)
    }
    pub fn meets(&self, p: Vec3, r: f32) -> bool {
        let d = self.seen(p);
        d.x.abs().max(d.y.abs()) <= self.half + r && d.z + r >= -BELOW * self.reach && r * 3.0 > self.texel
    }
    pub fn roams(&self) -> f32 {
        self.half * 2.0 - self.reach
    }
    pub fn range(&self) -> f32 {
        BELOW * self.reach + TOWARDS
    }
    fn rows(&self) -> [Vec4; 3] {
        let low = self.mid.z - BELOW * self.reach;
        [
            self.right.extend(-self.mid.x) / self.half,
            self.up.extend(-self.mid.y) / self.half,
            self.sun.extend(-low) / self.range(),
        ]
    }
    pub fn matrix(&self) -> Mat4 {
        let [x, y, z] = self.rows();
        Mat4::from_cols(x, y, z, Vec4::W).transpose()
    }
    pub fn on_map(&self) -> [Vec4; 3] {
        let [x, y, z] = self.rows();
        [x * 0.5 + Vec4::W * 0.5, y * 0.5 + Vec4::W * 0.5, z]
    }
    pub fn sides(&self) -> [Vec4; 5] {
        let (m, h) = (self.mid, self.half);
        [
            self.right.extend(h - m.x),
            (-self.right).extend(h + m.x),
            self.up.extend(h - m.y),
            (-self.up).extend(h + m.y),
            self.sun.extend(BELOW * self.reach - m.z),
        ]
    }
    pub fn corner(&self, size: u32) -> [u32; 2] {
        let mid = IVec2::new((self.mid.x / self.texel).round() as i32, (self.mid.y / self.texel).round() as i32);
        let first = mid - size as i32 / 2;
        [first.x.rem_euclid(DOTS) as u32, first.y.rem_euclid(DOTS) as u32]
    }
    pub fn place_of(&self, p: Vec3, r: f32) -> [f32; 4] {
        let (d, whole) = (self.seen(p), self.half * 2.0);
        let (x, y, r) = (d.x / whole + 0.5, d.y / whole + 0.5, r / whole);
        [x - r, y - r, x + r, y + r]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cascade {
    pub fit: Fit,
    pub drawn: u64,
    pub arrived: u64,
    pub busy: [f32; 4],
    pub wood: u64,
}
pub const NOWHERE: [f32; 4] = [2.0, 2.0, -1.0, -1.0];

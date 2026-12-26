use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

pub const SIDE: u32 = 10;
const NEAR: f32 = 0.05;
const ROOM: f32 = 0.1;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Piece {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub pool: u32,
    pub first: u32,
    pub rows: u32,
    pub last: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    pub pool: u32,
    pub first: u32,
    pub rows: u32,
    pub lo: Vec3,
    pub hi: Vec3,
    pub falls: bool,
}
impl Reach {
    fn step(&self, cam: Vec3) -> u32 {
        match cam.distance(cam.clamp(self.lo, self.hi)) {
            _ if self.falls => 1,
            d if d < 20.0 => 2,
            d if d < 80.0 => 4,
            _ => 8,
        }
    }
    pub fn pieces(&self, cam: Vec3) -> impl Iterator<Item = Piece> + use<> {
        let (rows, wide) = (self.step(cam), SIDE + 1);
        let (pool, first, last) = (self.pool, self.first, self.first + self.rows * wide);
        let one = move |r| Piece { at: [0.0; 2], size: [0.0; 2], pool, first: first + r * wide, rows, last };
        (0..self.rows).step_by((rows * SIDE) as usize).map(one)
    }
}

pub fn seen(planes: &[[f32; 4]], lo: Vec3, hi: Vec3) -> bool {
    let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5 + ROOM);
    planes.iter().all(|p| {
        let n = Vec3::new(p[0], p[1], p[2]);
        n.dot(mid) + n.abs().dot(half) + p[3] >= 0.0
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame(pub [f32; 4]);
impl Frame {
    pub const ALL: Self = Self([-1.0, -1.0, 1.0, 1.0]);
    pub const NONE: Self = Self([1.0, 1.0, -1.0, -1.0]);
    pub fn around(vp: &Mat4, lo: Vec3, hi: Vec3) -> Self {
        let mut f = Self::NONE.0;
        for k in 0..8 {
            let pick = |axis: usize| if k >> axis & 1 == 0 { lo[axis] - ROOM } else { hi[axis] + ROOM };
            let q = *vp * Vec3::new(pick(0), pick(1), pick(2)).extend(1.0);
            if q.w < NEAR {
                return Self::ALL;
            }
            let (x, y) = ((q.x / q.w).clamp(-1.0, 1.0), (q.y / q.w).clamp(-1.0, 1.0));
            f = [f[0].min(x), f[1].min(y), f[2].max(x), f[3].max(y)];
        }
        Self(f)
    }
    pub fn with(self, o: Self) -> Self {
        let (a, b) = (self.0, o.0);
        Self([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }
}

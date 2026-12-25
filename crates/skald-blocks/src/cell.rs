use glam::{IVec3, Vec3};

pub const EDGE: i32 = 32;
pub const CELLS: usize = (EDGE * EDGE * EDGE) as usize;
pub const AIR: Cell = Cell(0);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug, PartialOrd, Ord)]
pub struct Cell(pub u16);
pub const FALLS: u8 = 8;

impl Cell {
    pub fn new(kind: u16, state: u8) -> Self {
        Self(kind & 0x3ff | (state as u16) << 10)
    }
    pub fn kind(self) -> u16 {
        self.0 & 0x3ff
    }
    pub fn state(self) -> u8 {
        (self.0 >> 10) as u8
    }
    pub fn is_air(self) -> bool {
        self.kind() == 0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Key {
    pub level: u8,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl Key {
    pub fn new(level: u8, at: IVec3) -> Self {
        Self { level, x: at.x, y: at.y, z: at.z }
    }
    pub fn of(p: IVec3) -> Self {
        Self::new(0, p.div_euclid(IVec3::splat(EDGE)))
    }
    pub fn at(self) -> IVec3 {
        IVec3::new(self.x, self.y, self.z)
    }
    pub fn step(self) -> i32 {
        1 << self.level
    }
    pub fn size(self) -> i32 {
        EDGE << self.level
    }
    pub fn lo(self) -> IVec3 {
        self.at() * self.size()
    }
    pub fn middle(self) -> Vec3 {
        self.lo().as_vec3() + self.size() as f32 * 0.5
    }
    pub fn parent(self) -> Self {
        Self::new(self.level + 1, self.at().div_euclid(IVec3::splat(2)))
    }
    pub fn away(self, p: Vec3) -> f32 {
        let lo = self.lo().as_vec3();
        (lo - p).max(p - lo - self.size() as f32).max(Vec3::ZERO).length()
    }
}

pub fn block(p: Vec3) -> IVec3 {
    p.floor().as_ivec3()
}
pub fn index(p: IVec3) -> usize {
    (p.x + p.z * EDGE + p.y * EDGE * EDGE) as usize
}
pub fn place(i: usize) -> IVec3 {
    let i = i as i32;
    IVec3::new(i % EDGE, i / (EDGE * EDGE), i / EDGE % EDGE)
}
pub fn inside(p: IVec3) -> IVec3 {
    p.rem_euclid(IVec3::splat(EDGE))
}

pub const SIDES: [IVec3; 6] = [IVec3::NEG_X, IVec3::X, IVec3::NEG_Y, IVec3::Y, IVec3::NEG_Z, IVec3::Z];

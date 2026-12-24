//! Zellen und Stücke: wie eine Stelle der Welt heißt und was dort stehen kann.
use glam::{IVec3, Vec3};

/// Zellen je Kante eines Stücks
pub const EDGE: i32 = 32;
/// Zellen in einem Stück
pub const CELLS: usize = (EDGE * EDGE * EDGE) as usize;
pub const AIR: Cell = Cell(0);

/// Was an einer Stelle steht: unten zehn Bit die Art, darüber sechs Bit ihr Zustand. Bei Flüssigem heißt der Zustand,
/// wie viel fehlt: 0 = Quelle, 1 bis 7 = jedes Mal ein Achtel weniger, [`FALLS`] = fällt von oben
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug, PartialOrd, Ord)]
pub struct Cell(pub u16);
/// Zustand von Flüssigem, das herabfällt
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

/// Ein Stück der Welt. Auf Stufe `n` steht jede Zelle für `2^n` Meter, das Stück ist dort so viel größer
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
    /// Das feine Stück, in dem dieser Block liegt
    pub fn of(p: IVec3) -> Self {
        Self::new(0, p.div_euclid(IVec3::splat(EDGE)))
    }
    pub fn at(self) -> IVec3 {
        IVec3::new(self.x, self.y, self.z)
    }
    /// Meter je Zelle
    pub fn step(self) -> i32 {
        1 << self.level
    }
    /// Meter je Kante
    pub fn size(self) -> i32 {
        EDGE << self.level
    }
    /// Der Block an seiner unteren Ecke
    pub fn lo(self) -> IVec3 {
        self.at() * self.size()
    }
    pub fn middle(self) -> Vec3 {
        self.lo().as_vec3() + self.size() as f32 * 0.5
    }
    /// Das gröbere Stück, zu dem es gehört
    pub fn parent(self) -> Self {
        Self::new(self.level + 1, self.at().div_euclid(IVec3::splat(2)))
    }
    /// Abstand eines Orts von diesem Stück, 0 = darin
    pub fn away(self, p: Vec3) -> f32 {
        let lo = self.lo().as_vec3();
        (lo - p).max(p - lo - self.size() as f32).max(Vec3::ZERO).length()
    }
}

/// Block, in dem dieser Ort liegt
pub fn block(p: Vec3) -> IVec3 {
    p.floor().as_ivec3()
}
/// Platz einer Zelle in ihrem Stück. Schichten liegen übereinander, darin läuft x zuerst
pub fn index(p: IVec3) -> usize {
    (p.x + p.z * EDGE + p.y * EDGE * EDGE) as usize
}
/// Gegenstück zu [`index`]
pub fn place(i: usize) -> IVec3 {
    let i = i as i32;
    IVec3::new(i % EDGE, i / (EDGE * EDGE), i / EDGE % EDGE)
}
/// Platz eines Blocks in seinem feinen Stück
pub fn inside(p: IVec3) -> IVec3 {
    p.rem_euclid(IVec3::splat(EDGE))
}

/// Die sechs Seiten: −x, +x, −y, +y, −z, +z
pub const SIDES: [IVec3; 6] = [IVec3::NEG_X, IVec3::X, IVec3::NEG_Y, IVec3::Y, IVec3::NEG_Z, IVec3::Z];

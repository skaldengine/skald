use super::math::{One, Two};

pub type Reg = u16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    Num(Reg),
    Ref(Reg, Option<usize>),
    Dir(Reg, Reg),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clock {
    Dt,
    Time,
    Day,
    Hour,
    Year,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Num(f32),
    Param(usize),
    Clock(Clock),
    Own(usize),
    OwnBits(usize),
    Me,
    CellX,
    CellZ,
    Cell,
    Layer { at: Reg, col: usize },
    Around { at: Reg, col: usize },
    Highest { at: Reg, col: usize },
    Slope { at: Reg, col: usize },
    Of { who: Reg, table: usize, col: usize },
    OfBits { who: Reg, table: usize, col: usize },
    Exists { who: Reg, table: usize },
    One(One, Reg),
    Two(Two, Reg, Reg),
    Same(Reg, Reg),
    Select(Reg, Reg, Reg),
    SelectBits(Reg, Reg, Reg),
    Rand(u32),
    Noise(Reg, Reg, Reg),
    Near { table: usize, r: Reg, col: Option<usize> },
    Nearest { table: usize, r: Reg, col: Option<usize> },
    Total(usize),
    Distance { who: Reg, table: usize },
    Toward { who: Reg, table: usize },
    Way(usize),
}
impl Op {
    pub fn width(&self) -> u16 {
        if matches!(self, Op::Slope { .. } | Op::Toward { .. } | Op::Way(_)) { 2 } else { 1 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Program {
    pub steps: Vec<(Op, Reg)>,
    pub regs: Reg,
    pub outs: Vec<Val>,
    pub near: Vec<(usize, f32)>,
}

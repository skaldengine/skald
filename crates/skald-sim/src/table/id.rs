//! Kennungen: Zeile und wievielte Belegung der Zeile. Wer auf etwas zeigt, das es nicht mehr gibt, merkt es.
use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};

const ROW: u32 = 22;
/// So viele Zeilen hat eine Tabelle höchstens
pub const MOST: usize = 1 << ROW;

/// 0 = niemand
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Pod, Zeroable, Serialize, Deserialize)]
pub struct Id(pub u32);
impl Id {
    pub const NONE: Self = Self(0);
    /// `turn` ist nie 0, darum ist es auch die Kennung nie
    #[inline]
    pub fn new(row: usize, turn: u16) -> Self {
        Self((turn as u32) << ROW | row as u32)
    }
    #[inline]
    pub fn row(self) -> usize {
        (self.0 & (MOST as u32 - 1)) as usize
    }
    #[inline]
    pub fn turn(self) -> u16 {
        (self.0 >> ROW) as u16
    }
    pub fn some(self) -> bool {
        self.0 != 0
    }
}
/// Nächste Belegung derselben Zeile
pub(super) fn next_turn(t: u16) -> u16 {
    if t >= (1 << (32 - ROW)) - 1 { 1 } else { t + 1 }
}

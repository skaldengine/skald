//! Eine Spur: die Lagen eines Dings, nur dort, wo sich etwas ändert. Dazu Knochen in 30 statt 48 Byte.
use super::RATE;
use glam::{Quat, Vec3};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lay {
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    pub visible: bool,
}
#[derive(Default)]
pub(super) struct Keys(VecDeque<(f32, Lay)>);
/// Was von einem Ding bleibt, auch wenn es schon fort ist
pub(super) struct Track {
    pub model: String,
    pub glow: f32,
    pub tint: [f32; 4],
    pub born: Option<f32>,
    pub gone: Option<f32>,
    pub keys: Keys,
}
impl Track {
    pub fn bytes(&self) -> usize {
        size_of::<Self>() + self.keys.0.len() * size_of::<(f32, Lay)>()
    }
    /// War es da?
    pub fn there(&self, t: f32) -> bool {
        self.born.is_none_or(|b| t >= b - 0.5 / RATE) && self.gone.is_none_or(|g| t < g)
    }
}
impl Keys {
    pub fn add(&mut self, t: f32, l: Lay) {
        if self.0.back().is_none_or(|k| k.1 != l) {
            self.0.push_back((t, l));
        }
    }
    /// Was nur noch vor `old` galt, wird nicht mehr gebraucht
    pub fn forget(&mut self, old: f32) {
        while self.0.get(1).is_some_and(|k| k.0 < old) {
            self.0.pop_front();
        }
    }
    pub fn at(&self, t: f32) -> Option<Lay> {
        let k = self.0.partition_point(|f| f.0 <= t);
        let a = self.0.get(k.saturating_sub(1))?;
        let Some(b) = self.0.get(k).filter(|_| k > 0) else { return Some(a.1) };
        // Lange nichts: Es lag still und zog erst im letzten Abschnitt los
        let from = a.0.max(b.0 - 1.5 / RATE);
        let u = ((t - from) / (b.0 - from).max(1e-5)).clamp(0.0, 1.0);
        let (a, b) = (a.1, b.1);
        if a.pos.distance(b.pos) > 4.0 {
            return Some(a);
        }
        Some(Lay {
            pos: a.pos.lerp(b.pos, u),
            rot: a.rot.slerp(b.rot, u),
            scale: a.scale.lerp(b.scale, u),
            visible: a.visible,
        })
    }
}
/// Drei Zeilen einer Knochenmatrix: Drehung in Schritten von 1/8192, Verschiebung genau
#[derive(Clone, Copy)]
pub(super) struct Bone {
    turn: [i16; 9],
    at: [f32; 3],
}
const FINE: f32 = 8192.0;
pub(super) fn pack(skin: &[[[f32; 4]; 3]]) -> Box<[Bone]> {
    let one = |m: &[[f32; 4]; 3]| Bone {
        turn: std::array::from_fn(|i| (m[i / 3][i % 3] * FINE).round().clamp(-32767.0, 32767.0) as i16),
        at: [m[0][3], m[1][3], m[2][3]],
    };
    skin.iter().map(one).collect()
}
impl Bone {
    pub fn mix(&self, b: &Self, u: f32) -> Self {
        let near = |a: i16, b: i16| (a as f32 + (b as f32 - a as f32) * u).round() as i16;
        Self {
            turn: std::array::from_fn(|i| near(self.turn[i], b.turn[i])),
            at: std::array::from_fn(|i| self.at[i] + (b.at[i] - self.at[i]) * u),
        }
    }
    pub fn rows(&self) -> [[f32; 4]; 3] {
        let t = |i: usize| self.turn[i] as f32 / FINE;
        [0, 1, 2].map(|r| [t(r * 3), t(r * 3 + 1), t(r * 3 + 2), self.at[r]])
    }
}

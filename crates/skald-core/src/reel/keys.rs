//! Eine Spur: die Lagen eines Dings, nur dort, wo sich etwas ändert. Dazu Knochen in 28 statt 48 Byte.
use super::RATE;
use glam::{Quat, Vec3, Vec4};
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
    /// Wann die Spur begann. Ihr erster Eintrag ist älter: die Lage davor
    pub since: f32,
    /// Woran es hing, etwa die Waffe in der Hand einer Figur, 0 = nirgends
    pub on: u32,
    pub keys: Keys,
}
impl Track {
    pub fn bytes(&self) -> usize {
        size_of::<Self>() + self.keys.bytes()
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
    /// Was nach `t` kam, war falsch
    pub fn undo(&mut self, t: f32) {
        while self.0.back().is_some_and(|k| k.0 > t) {
            self.0.pop_back();
        }
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn bytes(&self) -> usize {
        self.0.len() * size_of::<(f32, Lay)>()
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
/// Ein Knochen, wie ihn die Karte bekommt (`anim::animator::skin_bone`): Drehung, Verschiebung als dualer Teil, Größe.
/// Die Drehung in Schritten von 1/32767
#[derive(Clone, Copy)]
pub(super) struct Bone {
    turn: [i16; 4],
    dual: [f32; 4],
    scale: f32,
}
const FINE: f32 = 32767.0;
pub(super) fn pack(skin: &[[[f32; 4]; 3]]) -> Box<[Bone]> {
    let one = |m: &[[f32; 4]; 3]| Bone::new(m[0].into(), m[1].into(), m[2][0]);
    skin.iter().map(one).collect()
}
impl Bone {
    fn new(q: Vec4, d: Vec4, scale: f32) -> Self {
        Self { turn: (q * FINE).round().to_array().map(|x| x as i16), dual: d.into(), scale }
    }
    fn turn(&self) -> Vec4 {
        Vec4::from(self.turn.map(f32::from)) / FINE
    }
    pub fn mix(&self, b: &Self, u: f32) -> Self {
        let (qa, qb) = (self.turn(), b.turn());
        // q und −q sind dieselbe Drehung, gemischt wird auf dem kurzen Weg
        let s = if qa.dot(qb) < 0.0 { -1.0 } else { 1.0 };
        let q = qa.lerp(qb * s, u);
        let d = Vec4::from(self.dual).lerp(Vec4::from(b.dual) * s, u);
        let k = q.length().max(1e-6).recip();
        let (q, d) = (q * k, d * k);
        Self::new(q, d - q * q.dot(d), self.scale + (b.scale - self.scale) * u)
    }
    pub fn rows(&self) -> [[f32; 4]; 3] {
        [self.turn().normalize_or(Vec4::W).into(), self.dual, [self.scale, 0.0, 0.0, 0.0]]
    }
}

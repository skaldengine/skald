//! Werte der binären Form. Ein Verweis hat 64 Bit: ob es eine Liste ist, ob der Wert gleich darin steckt, ob er
//! gepackt ist, welche Art, und den Rest als Stelle in der Datei oder als Wert.
use super::{Crate, In, PATHS};
use crate::usd::{Ref, Val, squeeze::numbers};
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

/// Zahlen einer Liste
const LONGEST: usize = 100_000_000;
/// Kürzere Listen sind nie gepackt
const SHORT: usize = 16;

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    Byte,
    Int,
    Uint,
    Long,
    Half,
    Float,
    Double,
}
use Unit::*;
impl Unit {
    fn size(self) -> usize {
        match self {
            Byte => 1,
            Half => 2,
            Int | Uint | Float => 4,
            Long | Double => 8,
        }
    }
    fn read(self, b: &[u8]) -> f64 {
        let four = || [b[0], b[1], b[2], b[3]];
        let eight = || std::array::from_fn(|k| b[k]);
        match self {
            Byte => b[0] as f64,
            Half => half(u16::from_le_bytes([b[0], b[1]])),
            Int => i32::from_le_bytes(four()) as f64,
            Uint => u32::from_le_bytes(four()) as f64,
            Float => f32::from_le_bytes(four()) as f64,
            Long => i64::from_le_bytes(eight()) as f64,
            Double => f64::from_le_bytes(eight()),
        }
    }
    fn all(self, b: &[u8]) -> Vec<f64> {
        b.chunks_exact(self.size()).map(|b| self.read(b)).collect()
    }
}
/// Zahl mit 16 Bit
fn half(x: u16) -> f64 {
    let (sign, e, m) = (if x >> 15 > 0 { -1.0 } else { 1.0 }, ((x >> 10) & 31) as i32, (x & 1023) as f64);
    sign * match e {
        0 => m * 2f64.powi(-24),
        31 if m == 0.0 => f64::INFINITY,
        31 => f64::NAN,
        _ => (1.0 + m / 1024.0) * 2f64.powi(e - 15),
    }
}
/// Woraus eine Art besteht, und wie viele davon
fn shape(kind: u8) -> Option<(Unit, usize)> {
    let vec = |k: u8| [Double, Float, Half, Int][k as usize];
    Some(match kind {
        1 | 2 => (Byte, 1),
        // 42 bis 44: `def` oder `class`, Rechte, Veränderlichkeit
        3 | 42..=44 => (Int, 1),
        4 => (Uint, 1),
        5 | 6 => (Long, 1),
        7 => (Half, 1),
        8 => (Float, 1),
        9 | 56 => (Double, 1),
        // Matrizen, dann Drehungen
        13 | 16 => (Double, 4),
        14 => (Double, 9),
        15 => (Double, 16),
        17 => (Float, 4),
        18 => (Half, 4),
        19..=22 => (vec(kind - 19), 2),
        23..=26 => (vec(kind - 23), 3),
        27..=30 => (vec(kind - 27), 4),
        _ => return None,
    })
}
const STRING: u8 = 10;
const TOKEN: u8 = 11;
const ASSET: u8 = 12;
const LINKS: u8 = 34;
const REFS: u8 = 35;
const CHOICES: u8 = 45;
const SAMPLES: u8 = 46;
const PAYLOAD: u8 = 47;
const TIMES: u8 = 48;
const TEXTS: u8 = 50;
const PAYLOADS: u8 = 55;

impl Crate<'_> {
    fn kind(rep: u64) -> u8 {
        ((rep >> 48) & 255) as u8
    }
    fn word(&self, kind: u8, k: u32) -> String {
        let w = if kind == STRING { self.string(k as usize) } else { self.token(k as usize) };
        w.into()
    }
    /// Was hier niemand braucht, ist leer
    pub(super) fn val(&self, rep: u64) -> Result<Val> {
        let (kind, own) = (Self::kind(rep), rep & ((1 << 48) - 1));
        if rep >> 63 > 0 {
            return if own == 0 { Ok(Val::default()) } else { self.list(rep) };
        }
        let word = [STRING, TOKEN, ASSET].contains(&kind);
        let within = (rep >> 62) & 1 > 0;
        if word {
            let k = if within { own as u32 } else { self.at(rep).four()? };
            return Ok(Val { texts: vec![self.word(kind, k)], ..Val::default() });
        }
        if kind == TIMES {
            let mut i = self.at(rep);
            let n = i.count(LONGEST)?;
            return Ok(Val { wide: 1, nums: Double.all(i.take(n * 8)?), texts: vec![] });
        }
        let Some((unit, wide)) = shape(kind) else { return Ok(Val::default()) };
        if !within {
            let nums = unit.all(self.at(rep).take(wide * unit.size())?);
            return Ok(turned(kind, Val { wide, nums, texts: vec![] }));
        }
        let b = own.to_le_bytes();
        let small = |k: usize| b[k] as i8 as f64;
        let nums = match unit {
            // Matrizen: nur die Schräge, der Rest ist 0
            _ if (13..=15).contains(&kind) => {
                let n = kind as usize - 11;
                (0..wide).map(|k| if k % (n + 1) == 0 { small(k / n) } else { 0.0 }).collect()
            }
            _ if wide > 1 => (0..wide).map(small).collect(),
            Double => vec![Float.read(&b)],
            Long => vec![Int.read(&b)],
            _ => vec![unit.read(&b)],
        };
        Ok(Val { wide, nums, texts: vec![] })
    }
    fn list(&self, rep: u64) -> Result<Val> {
        let (mut i, kind) = (self.at(rep), Self::kind(rep));
        // Früher stand davor, wie viele Richtungen die Liste hat
        if self.age < 5 {
            i.four()?;
        }
        let n = if self.age < 7 { i.four()? as usize } else { i.count(LONGEST)? };
        ensure!(n <= LONGEST, "a list in the file claims to have {n} entries, more than {LONGEST} are not possible");
        if [STRING, TOKEN, ASSET].contains(&kind) {
            let own = i.take(n * 4)?.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            return Ok(Val { texts: own.map(|k| self.word(kind, k)).collect(), ..Val::default() });
        }
        let Some((unit, wide)) = shape(kind) else { return Ok(Val::default()) };
        let packed = (rep >> 61) & 1 > 0 && n >= SHORT && wide == 1 && unit != Byte;
        let nums = match unit {
            _ if !packed => unit.all(i.take(n * wide * unit.size())?),
            Int => whole(&i.numbers(n)?),
            Uint => i.numbers(n)?.iter().map(|x| *x as u32 as f64).collect(),
            Long => whole(&numbers(i.packed()?, n, 8)?),
            _ => match i.take(1)?[0] {
                // Lauter ganze Zahlen
                b'i' => whole(&i.numbers(n)?),
                // Wenige verschiedene Werte, und welcher gilt
                b't' => {
                    let m = (i.four()? as usize).checked_mul(unit.size()).context("a list in the file is damaged")?;
                    let few = unit.all(i.take(m)?);
                    i.numbers(n)?.iter().map(|k| few.get(*k as usize).copied().unwrap_or(0.0)).collect()
                }
                _ => bail!("a list in the file is packed in an unknown way. Save it as .usda and try again"),
            },
        };
        Ok(turned(kind, Val { wide, nums, texts: vec![] }))
    }
    /// Werte zu Zeiten. Ohne `all` genügt der erste
    pub(super) fn samples(&self, rep: u64, all: bool) -> Result<Vec<(f64, Val)>> {
        if Self::kind(rep) != SAMPLES {
            return Ok(vec![]);
        }
        let mut i = self.at(rep).jump()?;
        let times = self.val(i.eight()?)?;
        let mut i = i.jump()?;
        let n = i.count(LONGEST / 8)?.min(times.nums.len());
        let n = if all { n } else { n.min(1) };
        times.nums.iter().take(n).map(|t| Ok((*t, self.val(i.eight()?)?))).collect()
    }
    /// Listen, die man ergänzen kann: Erst sagt ein Byte, welche Teile da sind. Gestrichenes und Reihenfolgen zählen
    /// nicht
    fn parts<T>(&self, rep: u64, mut one: impl FnMut(&mut In) -> Result<T>) -> Result<Vec<T>> {
        let mut i = self.at(rep);
        let (has, mut out) = (i.take(1)?[0], vec![]);
        for bit in [2, 4, 32, 64] {
            if has & bit > 0 {
                for _ in 0..i.count(PATHS)? {
                    out.push(one(&mut i)?);
                }
            }
        }
        Ok(out)
    }
    pub(super) fn links(&self, rep: u64) -> Result<Vec<String>> {
        if Self::kind(rep) != LINKS {
            return Ok(vec![]);
        }
        self.parts(rep, |i| Ok(self.path(i.four()? as usize)))
    }
    pub(super) fn refs(&self, rep: u64) -> Result<Vec<Ref>> {
        let kind = Self::kind(rep);
        let one = |i: &mut In| -> Result<Ref> {
            let (file, prim) = (self.string(i.four()? as usize).to_string(), self.path(i.four()? as usize));
            // Verschiebung und Dehnung der Zeit
            if kind == REFS || self.age >= 8 {
                i.take(16)?;
            }
            if kind == REFS {
                // Bemerkungen: Name und Wert, der irgendwo dazwischen liegt
                for _ in 0..i.count(PATHS)? {
                    i.four()?;
                    *i = i.jump()?;
                    i.eight()?;
                }
            }
            Ok(Ref { file, prim: if prim == "/" { String::new() } else { prim } })
        };
        match kind {
            REFS | PAYLOADS => self.parts(rep, one),
            PAYLOAD => Ok(vec![one(&mut self.at(rep))?]),
            _ => Ok(vec![]),
        }
    }
    pub(super) fn choices(&self, rep: u64) -> Result<BTreeMap<String, String>> {
        if Self::kind(rep) != CHOICES {
            return Ok(BTreeMap::new());
        }
        let mut i = self.at(rep);
        let mut out = BTreeMap::new();
        for _ in 0..i.count(PATHS)? {
            let set = self.string(i.four()? as usize).to_string();
            out.insert(set, self.string(i.four()? as usize).to_string());
        }
        Ok(out)
    }
    pub(super) fn texts(&self, rep: u64) -> Result<Vec<String>> {
        if Self::kind(rep) != TEXTS {
            return Ok(self.val(rep)?.texts);
        }
        let mut i = self.at(rep);
        (0..i.count(PATHS)?).map(|_| Ok(self.string(i.four()? as usize).to_string())).collect()
    }
}
fn whole(v: &[i64]) -> Vec<f64> {
    v.iter().map(|x| *x as f64).collect()
}
/// Drehungen stehen hier mit der reellen Zahl am Ende, in der Textform am Anfang
fn turned(kind: u8, mut v: Val) -> Val {
    if (16..=18).contains(&kind) {
        v.nums.chunks_exact_mut(4).for_each(|q| q.rotate_right(1));
    }
    v
}

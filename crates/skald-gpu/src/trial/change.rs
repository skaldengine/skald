use super::numbers::{put, without_chains};
use crate::pipeline::order::lines;
use std::collections::{HashMap, HashSet};

pub const HEAD: usize = 5;
const MEMORY: u32 = 5349;
const PUSHED: u32 = 9;
const UNEVEN: u32 = 5300;
const MOST: u32 = 0x3fff;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    NoNull,
    Numbers,
    AsWritten,
    Parts,
    Inside,
    Even,
    Stay,
    NoAtomics,
}
impl Change {
    pub const ALL: [Change; 8] = [
        Self::NoNull,
        Self::Numbers,
        Self::AsWritten,
        Self::Parts,
        Self::Inside,
        Self::Even,
        Self::Stay,
        Self::NoAtomics,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::NoNull => "no address is nothing",
            Self::Numbers => "addresses computed as numbers",
            Self::AsWritten => "every read from memory exactly as written",
            Self::Parts => "numbers read from memory one by one",
            Self::Inside => "numbers of textures kept inside the table",
            Self::Even => "one texture for all points of a group",
            Self::Stay => "no point is given up early",
            Self::NoAtomics => "no atomic steps",
        }
    }
    pub fn of(self, code: &[u32]) -> Option<Vec<u32>> {
        match self {
            Self::NoNull => Book::new(code)?.no_null(),
            Self::Numbers => without_chains(code),
            Self::AsWritten => Book::new(code)?.as_written(),
            Self::Parts => Book::new(code)?.parts(),
            Self::Inside => Book::new(code)?.inside(),
            Self::Even => Book::new(code)?.each(|w, out| {
                if op(w) != 71 || w[2] != UNEVEN {
                    out.extend(w)
                }
            }),
            Self::Stay => Book::new(code)?.each(|w, out| {
                if op(w) != 5380 {
                    out.extend(w)
                }
            }),
            Self::NoAtomics => Book::new(code)?.no_atomics(),
        }
    }
}

pub fn op(w: &[u32]) -> u32 {
    w[0] & 0xffff
}

struct Book<'a> {
    code: &'a [u32],
    all: Vec<&'a [u32]>,
    kinds: HashMap<u32, &'a [u32]>,
    of: HashMap<u32, u32>,
    next: u32,
    types: Vec<u32>,
}
impl<'a> Book<'a> {
    fn new(code: &'a [u32]) -> Option<Self> {
        let all = lines(code)?;
        let kinds = all.iter().filter(|w| (19..=33).contains(&op(w))).map(|w| (w[1], *w)).collect();
        let typed = |w: &&&[u32]| w.len() > 2 && matches!(op(w), 41..=61 | 65..=70 | 77..=250 | 400..=403);
        let of = all.iter().filter(typed).map(|w| (w[2], w[1])).collect();
        Some(Self { code, all, kinds, of, next: code[3], types: vec![] })
    }
    fn id(&mut self) -> u32 {
        self.next += 1;
        self.next - 1
    }
    fn kind(&self, value: u32) -> Option<&'a [u32]> {
        self.kinds.get(self.of.get(&value)?).copied()
    }
    fn made(&mut self, like: &[u32]) -> u32 {
        let same = self.kinds.values().find(|w| op(w) == like[0] && w[2..] == like[1..]).map(|w| w[1]);
        same.unwrap_or_else(|| {
            let id = self.id();
            put(&mut self.types, &[&[like[0], id], &like[1..]].concat());
            id
        })
    }
    fn number(&mut self, kind: u32, n: u32) -> u32 {
        let id = self.id();
        put(&mut self.types, &[43, kind, id, n]);
        id
    }
    fn each(self, mut turn: impl FnMut(&[u32], &mut Vec<u32>)) -> Option<Vec<u32>> {
        let mut out = vec![];
        self.all.iter().for_each(|w| turn(w, &mut out));
        self.done(out)
    }
    fn done(self, rest: Vec<u32>) -> Option<Vec<u32>> {
        let mut out = self.code[..HEAD].to_vec();
        out[3] = self.next;
        out.extend(&rest);
        if self.types.is_empty() {
            return Some(out);
        }
        let at: usize = lines(&out)?.iter().take_while(|w| op(w) != 54).map(|w| w.len()).sum();
        out.splice(HEAD + at..HEAD + at, self.types);
        Some(out)
    }
    fn in_memory(&self, pointer: u32) -> bool {
        self.kind(pointer).is_some_and(|k| op(k) == 32 && k[2] == MEMORY)
    }
    fn as_written(self) -> Option<Vec<u32>> {
        let mut out = vec![];
        for w in &self.all {
            let at = match op(w) {
                61 if self.in_memory(w[3]) => 4,
                62 if self.in_memory(w[1]) => 3,
                _ => w.len(),
            };
            let from = out.len();
            out.extend(*w);
            if at < w.len() {
                out[from + at] |= 1;
            }
        }
        self.done(out)
    }
    fn parts(mut self) -> Option<Vec<u32>> {
        let mut out = vec![];
        for w in self.all.clone() {
            let kind = self.kinds.get(w.get(1).unwrap_or(&0)).copied().filter(|k| op(k) == 23);
            let (61, Some(k), true) = (op(w), kind, w.len() == 6 && self.in_memory(w[3])) else {
                out.extend(w);
                continue;
            };
            let bits = self.kinds.get(&k[2]).map(|s| s[2])?;
            let (pointer, count) = (self.made(&[32, MEMORY, k[2]]), self.made(&[21, 32, 0]));
            let mut all = vec![];
            for i in 0..k[3] {
                let (nr, at, one) = (self.number(count, i), self.id(), self.id());
                put(&mut out, &[65, pointer, at, w[3], nr]);
                put(&mut out, &[61, k[2], one, at, 2, (bits / 8).min(w[5])]);
                all.push(one);
            }
            put(&mut out, &[&[80, w[1], w[2]], &all[..]].concat());
        }
        self.done(out)
    }
    fn inside(mut self) -> Option<Vec<u32>> {
        let fixed: HashSet<u32> = self.all.iter().filter(|w| op(w) == 43).map(|w| w[2]).collect();
        let mut out = vec![];
        for w in self.all.clone() {
            let table = op(w) == 65
                && self.kind(w[3]).is_some_and(|p| p[2] == 0 && self.kinds.get(&p[3]).is_some_and(|k| op(k) == 29));
            if !table || fixed.contains(&w[4]) {
                out.extend(w);
                continue;
            }
            let kind = *self.of.get(&w[4])?;
            let (most, new) = (self.number(kind, MOST), self.id());
            put(&mut out, &[199, kind, new, w[4], most]);
            let from = out.len();
            out.extend(w);
            out[from + 4] = new;
        }
        self.done(out)
    }
    fn no_null(mut self) -> Option<Vec<u32>> {
        let first = |b: &Self, chain: u32| {
            let base = b.all.iter().find(|w| op(w) == 65 && w[2] == chain)?[3];
            let k = b.kind(base).filter(|k| k[2] == PUSHED)?;
            let one = b.kinds.get(&k[3])?.get(2)?;
            b.kinds.get(one).filter(|k| op(k) == 32 && k[2] == MEMORY).map(|k| (base, k[1]))
        };
        let (count, wide) = (self.made(&[21, 32, 0]), self.made(&[21, 64, 0]));
        let (truth, none, zero) = (self.made(&[20]), self.number(count, 0), self.id());
        put(&mut self.types, &[43, wide, zero, 0, 0]);
        let mut out = vec![];
        if !self.all.iter().any(|w| op(w) == 17 && w[1] == 11) {
            put(&mut out, &[17, 11]);
        }
        for w in self.all.clone() {
            let pointer = op(w) == 61 && self.kinds.get(&w[1]).is_some_and(|k| op(k) == 32 && k[2] == MEMORY);
            let Some((base, kind)) = pointer.then(|| first(&self, w[3])).flatten() else {
                out.extend(w);
                continue;
            };
            let at = self.made(&[32, PUSHED, kind]);
            let [old, nr, chain, other, there, bad, new] = std::array::from_fn(|_| self.id());
            put(&mut out, &[61, w[1], old, w[3]]);
            put(&mut out, &[117, wide, nr, old]);
            put(&mut out, &[65, at, chain, base, none]);
            put(&mut out, &[61, kind, other, chain]);
            put(&mut out, &[117, wide, there, other]);
            put(&mut out, &[170, truth, bad, nr, zero]);
            put(&mut out, &[169, wide, new, bad, there, nr]);
            put(&mut out, &[120, w[1], w[2], new]);
        }
        self.done(out)
    }
    fn no_atomics(mut self) -> Option<Vec<u32>> {
        let mut out = vec![];
        for w in self.all.clone() {
            if op(w) != 237 {
                out.extend(w);
                continue;
            }
            let (truth, less, new) = (self.made(&[20]), self.id(), self.id());
            put(&mut out, &[61, w[1], w[2], w[3], 2, 4]);
            put(&mut out, &[176, truth, less, w[6], w[2]]);
            put(&mut out, &[169, w[1], new, less, w[6], w[2]]);
            put(&mut out, &[62, w[3], new, 2, 4]);
        }
        self.done(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(all: &[&[u32]]) -> Vec<u32> {
        let mut code = vec![0x0723_0203, 0x0001_0600, 0, 40, 0];
        all.iter().for_each(|w| put(&mut code, w));
        code
    }
    fn ops(code: &[u32]) -> Vec<u32> {
        lines(code).unwrap().iter().map(|w| op(w)).collect()
    }
    fn reads() -> Vec<u32> {
        module(&[
            &[15, 5, 30, 0],
            &[5, 8, 0],
            &[71, 11, UNEVEN],
            &[22, 1, 32],
            &[23, 2, 1, 2],
            &[32, 3, MEMORY, 2],
            &[21, 4, 32, 0],
            &[54, 5, 30, 0, 6],
            &[248, 7],
            &[65, 3, 8, 9, 10],
            &[61, 2, 11, 8, 2, 8],
            &[237, 4, 12, 13, 14, 15, 16],
            &[253],
            &[56],
        ])
    }
    #[test]
    fn a_pair_of_numbers_is_read_one_by_one() {
        let new = Change::Parts.of(&reads()).unwrap();
        assert_eq!(ops(&new), [15, 5, 71, 22, 23, 32, 21, 32, 43, 43, 54, 248, 65, 65, 61, 65, 61, 80, 237, 253, 56]);
    }
    #[test]
    fn a_read_is_marked_and_nothing_else_changes() {
        let (old, new) = (reads(), Change::AsWritten.of(&reads()).unwrap());
        assert_eq!(old.iter().zip(&new).filter(|(a, b)| a != b).map(|(a, b)| (*a, *b)).collect::<Vec<_>>(), [(2, 3)]);
    }
    #[test]
    fn the_smaller_number_is_written_without_an_atomic_step() {
        let new = Change::NoAtomics.of(&reads()).unwrap();
        assert_eq!(ops(&new)[7..], [20, 54, 248, 65, 61, 61, 176, 169, 62, 253, 56]);
    }
}

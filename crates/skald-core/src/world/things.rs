mod list;
pub(super) mod still;
mod ties;
mod words;

use super::Entity;
use words::Words;

pub type What = u16;
pub const CHAR: What = 1;
pub const MISTY: What = 2;
pub const LOOSE: What = 4;
pub const SHINES: What = 8;
pub const NAMED: What = 16;
pub const CLIMB: What = 32;
pub const HELD: What = 64;
pub const STUCK: What = 128;
pub const BOAT: What = 256;
pub const PLANE: What = 512;
pub const FALLS: What = 1024;
pub const DRAWN: What = 2048;
pub const FLAT: What = 4096;
const NOW: What = 1 << 13;
const BEFORE: What = 1 << 14;
const ROUND: What = 1 << 15;
const STRIDE: usize = 32;

pub(super) fn touched(m: What) -> bool {
    m & ROUND != 0
}
fn what(e: &Entity) -> What {
    let bit = |on: bool, b: What| if on { b } else { 0 };
    bit(e.char.is_some(), CHAR)
        | bit(e.body.as_ref().is_some_and(|b| b.mass > 0.0), LOOSE)
        | bit(e.light.is_some() || e.fire.is_some(), SHINES)
        | bit(e.mist.is_some(), MISTY)
        | bit(!e.name.is_empty(), NAMED)
        | bit(e.rope.is_some() || e.ladder.is_some(), CLIMB)
        | bit(e.held.is_some(), HELD)
        | bit(!e.decals.is_empty(), STUCK)
        | bit(e.boat.is_some(), BOAT)
        | bit(e.plane.is_some(), PLANE)
        | bit(e.falls > 0.0 && e.body.as_ref().is_some_and(|b| b.mass <= 0.0), FALLS)
        | bit(e.sprite.is_some(), DRAWN)
        | bit(e.body2.is_some(), FLAT)
}

#[derive(Default)]
pub struct Things {
    all: Vec<Entity>,
    mark: Vec<What>,
    ids: Vec<u32>,
    words: Words,
    ties: Vec<u8>,
    still: Vec<u64>,
    strange: bool,
}
impl Things {
    #[inline]
    pub fn at(&self, id: u32) -> Option<usize> {
        let far = id.checked_sub(*self.ids.first()?)? as usize;
        match self.ids.get(far) {
            Some(i) if *i == id => Some(far),
            _ => self.ids[..far.min(self.ids.len())].binary_search(&id).ok(),
        }
    }
    pub(super) fn runs(&self) -> Vec<(u32, u32)> {
        let mut runs: Vec<(u32, u32)> = vec![];
        for id in &self.ids {
            match runs.last_mut() {
                Some(r) if r.1 == *id => r.1 += 1,
                _ => runs.push((*id, *id + 1)),
            }
        }
        runs
    }
    pub(crate) fn begin(&mut self) {
        self.rest();
        self.stamp_strangers();
        let old = NOW | BEFORE;
        let (mut k, mut moved) = (0, 0);
        while let Some(i) = self.scan(k, old) {
            let m = self.mark[i];
            moved += (m & NOW != 0) as usize;
            let own = if m & NOW != 0 {
                self.words.renew(i, &self.all[i]);
                self.still[i] = still::stamp(&self.all[i]);
                what(&self.all[i]) | BEFORE
            } else {
                m & !old
            };
            self.mark[i] = own | m & ROUND;
            k = i + 1;
        }
        crate::tally::add("thing touched", moved);
    }
    pub fn rest(&mut self) {
        let mut k = 0;
        while let Some(i) = self.scan(k, NOW) {
            let e = &mut self.all[i];
            (e.prev, e.shown) = (e.xform(), e.is_drawn());
            k = i + 1;
        }
    }
    #[inline]
    fn scan(&self, from: usize, marks: What) -> Option<usize> {
        let rest = self.mark.get(from..)?;
        let blocks = rest.as_chunks::<STRIDE>().0;
        let hit = blocks.iter().position(|c| c.iter().fold(0, |a, m| a | m) & marks != 0);
        let block = hit.unwrap_or(blocks.len()) * STRIDE;
        rest[block..].iter().position(|m| m & marks != 0).map(|i| from + block + i)
    }
    #[inline]
    pub fn next(&self, mut from: usize, kind: What) -> Option<usize> {
        loop {
            let i = self.scan(from, kind | NOW)?;
            let m = self.mark[i];
            if (if m & NOW != 0 { what(&self.all[i]) } else { m }) & kind != 0 {
                return Some(i);
            }
            from = i + 1;
        }
    }
    pub fn of(&self, kind: What) -> impl Iterator<Item = &Entity> {
        self.places(kind).map(|i| &self.all[i])
    }
    pub fn places(&self, kind: What) -> impl Iterator<Item = usize> {
        let mut k = 0;
        std::iter::from_fn(move || {
            let i = self.next(k, kind)?;
            k = i + 1;
            Some(i)
        })
    }
    #[inline]
    pub(crate) fn next_touched(&self, from: usize) -> Option<usize> {
        self.scan(from, NOW | BEFORE)
    }
    pub(super) fn begin_round(&mut self) {
        self.mark.iter_mut().for_each(|m| *m &= !ROUND);
    }
    pub(super) fn next_in_round(&self, from: usize) -> Option<usize> {
        self.scan(from, ROUND | NOW | CHAR | LOOSE | CLIMB | BOAT)
    }
    pub(super) fn touched_in_round(&self, i: usize) -> bool {
        touched(self.mark[i])
    }

    pub fn push(&mut self, e: Entity) {
        self.mark.push(what(&e) | NOW | ROUND);
        self.still.push(0);
        self.ties.push(ties::fresh(&e));
        self.words.push(&e);
        self.ids.push(e.id);
        self.all.push(e);
    }
    pub(super) fn push_as(&mut self, e: Entity, mark: What) {
        self.mark.push(mark);
        self.still.push(0);
        self.strange = true;
        self.ties.push(ties::known(&e));
        self.words.push(&e);
        self.ids.push(e.id);
        self.all.push(e);
    }
    pub fn reserve(&mut self, n: usize) {
        self.all.reserve(n);
        self.mark.reserve(n);
        self.still.reserve(n);
        self.ties.reserve(n);
        self.ids.reserve(n);
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&Entity) -> bool) {
        let (mut i, mut kept) = (0, 0);
        let (mark, ids, words, ties) = (&mut self.mark, &mut self.ids, &mut self.words, &mut self.ties);
        let still = &mut self.still;
        self.all.retain(|e| {
            let on = keep(e);
            if on {
                (mark[kept], ids[kept], ties[kept], still[kept]) = (mark[i], ids[i], ties[i], still[i]);
                words.shift(i, kept);
                kept += 1;
            }
            i += 1;
            on
        });
        mark.truncate(kept);
        still.truncate(kept);
        ties.truncate(kept);
        ids.truncate(kept);
        words.truncate(kept);
    }
    pub fn remove(&mut self, i: usize) -> Entity {
        self.mark.remove(i);
        self.still.remove(i);
        self.ties.remove(i);
        self.ids.remove(i);
        self.words.remove(i);
        self.all.remove(i)
    }
    pub fn last_mut(&mut self) -> Option<&mut Entity> {
        *self.mark.last_mut()? |= NOW | ROUND;
        self.ties.last_mut().into_iter().for_each(ties::spoil);
        self.all.last_mut()
    }
    pub(crate) fn pick(&mut self, places: impl Iterator<Item = usize>) -> Vec<&mut Entity> {
        let (mut rest, mut from) = (&mut self.all[..], 0);
        let mut out = vec![];
        for i in places {
            self.mark[i] |= NOW | ROUND;
            ties::spoil(&mut self.ties[i]);
            let Some((e, after)) = std::mem::take(&mut rest).get_mut(i - from..).and_then(|r| r.split_first_mut())
            else {
                break;
            };
            (rest, from) = (after, i + 1);
            out.push(e);
        }
        out
    }
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Entity> {
        self.mark.iter_mut().for_each(|m| *m |= NOW | ROUND);
        self.ties.iter_mut().for_each(ties::spoil);
        self.all.iter_mut()
    }
    pub(crate) fn truncate(&mut self, n: usize) {
        self.all.truncate(n);
        self.mark.truncate(n);
        self.still.truncate(n);
        self.ties.truncate(n);
        self.ids.truncate(n);
        self.words.truncate(n);
    }
    pub(super) fn take(&mut self) -> impl Iterator<Item = (Entity, What)> + use<> {
        self.ids.clear();
        self.still.clear();
        self.ties.clear();
        self.words.truncate(0);
        std::mem::take(&mut self.all).into_iter().zip(std::mem::take(&mut self.mark))
    }
}

#[cfg(test)]
mod tests;

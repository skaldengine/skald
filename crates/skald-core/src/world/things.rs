//! Alle Dinge der Welt, geordnet nach ihrer Nummer. Die meisten stehen nur da: Gras, Steine, Mauern. Zu jedem steht
//! daneben in zwei Bytes, was es ist und ob es gerade jemand angefasst hat. Wer nur Figuren sucht oder nur wissen will,
//! was sich bewegt hat, sieht diese Bytes durch statt zehntausender Dinge.
use super::Entity;
use std::{
    ops::{Deref, Index, IndexMut},
    slice::SliceIndex,
};

/// Was ein Ding ist. Mehreres zugleich geht: `CHAR | LOOSE`
pub type What = u16;
/// Figur
pub const CHAR: What = 1;
/// Hängt an einem anderen
pub const HANGS: What = 2;
/// Loser Körper
pub const LOOSE: What = 4;
/// Trägt eine Lampe oder brennt
pub const SHINES: What = 8;
/// Hat einen Namen
pub const NAMED: What = 16;
/// Seil oder Leiter
pub const CLIMB: What = 32;
/// Vor das Auge gehalten, siehe `lens.rs`
pub const HELD: What = 64;
/// Angefasst seit Beginn dieses Bildes
const NOW: What = 1 << 13;
/// Angefasst im Bild davor
const BEFORE: What = 1 << 14;
/// Angefasst seit Beginn der Runde, siehe `keep.rs`
const ROUND: What = 1 << 15;
/// So viele Marken prüft der Prozessor auf einmal
const STRIDE: usize = 16;

/// Sagt diese Marke, dass ihr Ding in der Runde schon angefasst wurde?
pub(super) fn touched(m: What) -> bool {
    m & ROUND != 0
}
fn what(e: &Entity) -> What {
    let bit = |on: bool, b: What| if on { b } else { 0 };
    bit(e.char.is_some(), CHAR)
        | bit(e.attach.is_some(), HANGS)
        | bit(e.body.as_ref().is_some_and(|b| b.mass > 0.0), LOOSE)
        | bit(e.light.is_some() || e.fire.is_some(), SHINES)
        | bit(!e.name.is_empty(), NAMED)
        | bit(e.rope.is_some() || e.ladder.is_some(), CLIMB)
        | bit(e.held.is_some(), HELD)
}

/// Lesen geht wie bei einer Liste. Wer eines ändern will, nimmt `things[i]` oder `iter_mut`: Beides setzt die Marke.
#[derive(Default)]
pub struct Things {
    all: Vec<Entity>,
    mark: Vec<What>,
}
impl Things {
    /// Beginn eines Bildes. Was seit dem letzten angefasst wurde, war bis eben in Bewegung
    pub(crate) fn begin(&mut self) {
        self.rest();
        let old = NOW | BEFORE;
        let mut k = 0;
        while let Some(i) = self.scan(k, old) {
            let m = self.mark[i];
            let own = if m & NOW != 0 { what(&self.all[i]) | BEFORE } else { m & !old };
            self.mark[i] = own | m & ROUND;
            k = i + 1;
        }
    }
    /// Alles steht: Was sich in diesem Bild bewegte, hat keinen Weg mehr hinter sich
    pub fn rest(&mut self) {
        let mut k = 0;
        while let Some(i) = self.scan(k, NOW) {
            let e = &mut self.all[i];
            e.prev = e.xform();
            k = i + 1;
        }
    }
    /// Das erste ab `from`, an dem eine dieser Marken steht
    #[inline]
    fn scan(&self, from: usize, marks: What) -> Option<usize> {
        let rest = self.mark.get(from..)?;
        let block = rest.chunks(STRIDE).position(|c| c.iter().fold(0, |a, m| a | m) & marks != 0)? * STRIDE;
        rest[block..].iter().position(|m| m & marks != 0).map(|i| from + block + i)
    }
    /// Das nächste dieser Art ab `from`. Für Schleifen, die dabei die Welt ändern:
    /// `while let Some(i) = things.next(k, CHAR) { k = i + 1; … }`
    #[inline]
    pub fn next(&self, mut from: usize, kind: What) -> Option<usize> {
        loop {
            // Was gerade erst angefasst wurde, kann inzwischen etwas anderes sein
            let i = self.scan(from, kind | NOW)?;
            let m = self.mark[i];
            if (if m & NOW != 0 { what(&self.all[i]) } else { m }) & kind != 0 {
                return Some(i);
            }
            from = i + 1;
        }
    }
    /// Alle dieser Art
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
    /// Das nächste ab `from`, das in diesem oder dem letzten Bild jemand angefasst hat
    #[inline]
    pub(crate) fn next_touched(&self, from: usize) -> Option<usize> {
        self.scan(from, NOW | BEFORE)
    }
    /// Ab hier zählt, wer angefasst wird
    pub(super) fn begin_round(&mut self) {
        self.mark.iter_mut().for_each(|m| *m &= !ROUND);
    }
    pub(super) fn touched_in_round(&self, i: usize) -> bool {
        touched(self.mark[i])
    }

    pub fn push(&mut self, e: Entity) {
        self.mark.push(what(&e) | NOW | ROUND);
        self.all.push(e);
    }
    /// Eines, das schon so dastand, mit seiner alten Marke
    pub(super) fn push_as(&mut self, e: Entity, mark: What) {
        self.mark.push(mark);
        self.all.push(e);
    }
    pub fn reserve(&mut self, n: usize) {
        self.all.reserve(n);
        self.mark.reserve(n);
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&Entity) -> bool) {
        let (mut i, mark) = (0, &mut self.mark);
        let mut kept = 0;
        self.all.retain(|e| {
            let on = keep(e);
            if on {
                mark[kept] = mark[i];
                kept += 1;
            }
            i += 1;
            on
        });
        mark.truncate(kept);
    }
    pub fn remove(&mut self, i: usize) -> Entity {
        self.mark.remove(i);
        self.all.remove(i)
    }
    pub fn last_mut(&mut self) -> Option<&mut Entity> {
        *self.mark.last_mut()? |= NOW | ROUND;
        self.all.last_mut()
    }
    /// Diese zugleich, zum Ändern auf mehreren Kernen. `places` steigt auf
    pub(crate) fn pick(&mut self, places: impl Iterator<Item = usize>) -> Vec<&mut Entity> {
        let (mut rest, mut from) = (&mut self.all[..], 0);
        let mut out = vec![];
        for i in places {
            self.mark[i] |= NOW | ROUND;
            let Some((e, after)) = std::mem::take(&mut rest).get_mut(i - from..).and_then(|r| r.split_first_mut())
            else {
                break;
            };
            (rest, from) = (after, i + 1);
            out.push(e);
        }
        out
    }
    /// Alle, zum Ändern. Danach gelten alle als angefasst: in jedem Bild also besser `next`
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Entity> {
        self.mark.iter_mut().for_each(|m| *m |= NOW | ROUND);
        self.all.iter_mut()
    }
    /// Alle geliehen, ohne dass es jemand merkt: nur für den, der sie danach wieder genauso hinstellt
    pub(crate) fn lent(&mut self) -> &mut [Entity] {
        &mut self.all
    }
    pub(crate) fn truncate(&mut self, n: usize) {
        self.all.truncate(n);
        self.mark.truncate(n);
    }
    /// Alle mit ihren Marken herausnehmen
    pub(super) fn take(&mut self) -> impl Iterator<Item = (Entity, What)> + use<> {
        std::mem::take(&mut self.all).into_iter().zip(std::mem::take(&mut self.mark))
    }
}
impl Deref for Things {
    type Target = [Entity];
    #[inline]
    fn deref(&self) -> &[Entity] {
        &self.all
    }
}
impl<I: SliceIndex<[Entity]>> Index<I> for Things {
    type Output = I::Output;
    #[inline]
    fn index(&self, i: I) -> &I::Output {
        &self.all[i]
    }
}
impl IndexMut<usize> for Things {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut Entity {
        self.mark[i] |= NOW | ROUND;
        &mut self.all[i]
    }
}
impl<'a> IntoIterator for &'a Things {
    type Item = &'a Entity;
    type IntoIter = std::slice::Iter<'a, Entity>;
    fn into_iter(self) -> Self::IntoIter {
        self.all.iter()
    }
}
impl<'a> IntoIterator for &'a mut Things {
    type Item = &'a mut Entity;
    type IntoIter = std::slice::IterMut<'a, Entity>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc, world::World};
    use glam::Vec3;
    /// Welt mit `n` leeren Dingen, jedes zehnte heißt wie seine Stelle
    fn world(n: usize) -> World {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        for i in 0..n {
            w.add(&if i % 10 == 3 { format!("n{i}") } else { String::new() }, "");
        }
        w
    }
    #[test]
    fn only_what_was_touched_is_looked_at() {
        let mut w = world(100);
        w.entities.begin();
        w.entities.begin();
        let moving = |w: &World| {
            let (mut k, mut all) = (0, vec![]);
            while let Some(i) = w.entities.next_touched(k) {
                all.push(i);
                k = i + 1;
            }
            all
        };
        assert_eq!(moving(&w), [0usize; 0]);
        w.entities[40].pos = Vec3::X;
        w.entities[99].pos = Vec3::X;
        assert_eq!(moving(&w), [40, 99]);
        assert_eq!(w.entities[40].prev.w_axis.x, 0.0);
        w.entities.begin();
        assert_eq!(w.entities[40].prev.w_axis.x, 1.0, "the way of the last picture is over");
        assert_eq!(moving(&w), [40, 99], "colliders follow in the next picture at the latest");
        w.entities.begin();
        assert_eq!(moving(&w), [0usize; 0]);
    }
    #[test]
    fn kinds_follow_every_change() {
        let mut w = world(50);
        let named = |w: &World| w.entities.places(NAMED).collect::<Vec<_>>();
        assert_eq!(named(&w), [3, 13, 23, 33, 43]);
        w.entities.begin();
        w.entities[7].name = "new".into();
        w.entities[13].name.clear();
        assert_eq!(named(&w), [3, 7, 23, 33, 43], "in the same picture");
        w.entities.begin();
        assert_eq!(named(&w), [3, 7, 23, 33, 43]);
        w.entities.retain(|e| e.name != "n23");
        w.entities.remove(0);
        assert_eq!(named(&w), [2, 6, 31, 41]);
        assert_eq!(w.find("n33"), Some(w.entities[31].id));
    }
}

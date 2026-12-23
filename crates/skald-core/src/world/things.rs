//! Alle Dinge der Welt, geordnet nach ihrer Nummer. Die meisten stehen nur da: Gras, Steine, Mauern. Zu jedem steht
//! daneben in zwei Bytes, was es ist und ob es gerade jemand angefasst hat. Wer nur Figuren sucht oder nur wissen will,
//! was sich bewegt hat, sieht diese Bytes durch statt zehntausender Dinge. Auch die Nummern stehen dicht beieinander.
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
/// Trägt Aufkleber
pub const STUCK: What = 128;
/// Boot
pub const BOAT: What = 256;
/// Flugzeug
pub const PLANE: What = 512;
/// Steht fest und fällt, sobald es nichts mehr trägt, siehe `stand.rs`
pub const FALLS: What = 1024;
/// Hat ein Bild aus `sprites/`
pub const DRAWN: What = 2048;
/// Hat einen Körper in 2D
pub const FLAT: What = 4096;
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
        | bit(!e.decals.is_empty(), STUCK)
        | bit(e.boat.is_some(), BOAT)
        | bit(e.plane.is_some(), PLANE)
        | bit(e.falls > 0.0 && e.body.as_ref().is_some_and(|b| b.mass <= 0.0), FALLS)
        | bit(e.sprite.is_some(), DRAWN)
        | bit(e.body2.is_some(), FLAT)
}

/// Lesen geht wie bei einer Liste. Wer eines ändern will, nimmt `things[i]` oder `iter_mut`: Beides setzt die Marke.
#[derive(Default)]
pub struct Things {
    all: Vec<Entity>,
    mark: Vec<What>,
    ids: Vec<u32>,
    /// Seit dem letzten Bildbeginn zog mit, was an anderem hängt / davor fiel das einmal aus, siehe [`Self::following`]
    followed: bool,
    missed: bool,
}
impl Things {
    /// Stelle des Dings mit dieser Nummer
    #[inline]
    pub fn at(&self, id: u32) -> Option<usize> {
        // Fehlt keine Nummer davor, steht es genau so weit hinter dem ersten wie seine Nummer. Weiter hinten nie
        let far = id.checked_sub(*self.ids.first()?)? as usize;
        match self.ids.get(far) {
            Some(i) if *i == id => Some(far),
            _ => self.ids[..far.min(self.ids.len())].binary_search(&id).ok(),
        }
    }
    /// Nummern von … bis …, die es gibt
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
    /// Beginn eines Bildes. Was seit dem letzten angefasst wurde, war bis eben in Bewegung
    pub(crate) fn begin(&mut self) {
        self.rest();
        self.missed |= !std::mem::take(&mut self.followed);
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
    /// Hat es in diesem oder dem letzten Bild jemand angefasst?
    #[inline]
    pub(crate) fn is_touched(&self, i: usize) -> bool {
        self.mark[i] & (NOW | BEFORE) != 0
    }
    /// Jetzt zieht mit, was an anderem hängt. Gibt zurück, ob dabei jedes zählt: Die Marken sagen es nur, solange kein
    /// Bild ausfiel
    pub(crate) fn following(&mut self) -> bool {
        self.followed = true;
        std::mem::take(&mut self.missed)
    }
    /// Ab hier zählt, wer angefasst wird
    pub(super) fn begin_round(&mut self) {
        self.mark.iter_mut().for_each(|m| *m &= !ROUND);
    }
    /// Das nächste ab `from`, das sich in der Runde bewegt haben kann. Was sich von selbst bewegt, zählt immer
    pub(super) fn next_in_round(&self, from: usize) -> Option<usize> {
        self.scan(from, ROUND | NOW | CHAR | HANGS | LOOSE | CLIMB | BOAT)
    }
    pub(super) fn touched_in_round(&self, i: usize) -> bool {
        touched(self.mark[i])
    }

    pub fn push(&mut self, e: Entity) {
        self.mark.push(what(&e) | NOW | ROUND);
        self.ids.push(e.id);
        self.all.push(e);
    }
    /// Eines, das schon so dastand, mit seiner alten Marke
    pub(super) fn push_as(&mut self, e: Entity, mark: What) {
        self.mark.push(mark);
        self.ids.push(e.id);
        self.all.push(e);
    }
    pub fn reserve(&mut self, n: usize) {
        self.all.reserve(n);
        self.mark.reserve(n);
        self.ids.reserve(n);
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&Entity) -> bool) {
        let (mut i, mut kept) = (0, 0);
        let (mark, ids) = (&mut self.mark, &mut self.ids);
        self.all.retain(|e| {
            let on = keep(e);
            if on {
                (mark[kept], ids[kept]) = (mark[i], ids[i]);
                kept += 1;
            }
            i += 1;
            on
        });
        mark.truncate(kept);
        ids.truncate(kept);
    }
    pub fn remove(&mut self, i: usize) -> Entity {
        self.mark.remove(i);
        self.ids.remove(i);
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
        self.ids.truncate(n);
    }
    /// Alle mit ihren Marken herausnehmen
    pub(super) fn take(&mut self) -> impl Iterator<Item = (Entity, What)> + use<> {
        self.ids.clear();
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
mod tests;

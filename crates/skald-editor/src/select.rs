//! Was ausgewählt, unter der Maus, versteckt oder gesperrt ist. Alle Bereiche zeigen dieselbe Auswahl.
use skald_edit::{Item, Project, RowId, ThingId};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Selection {
    /// Das zuletzt gewählte steht hinten: Es bestimmt Achsen und Anzeige
    items: Vec<Item>,
    has: HashSet<Item>,
    /// Ding unter der Maus, im Bild oder im Baum
    pub hover: Option<Item>,
    /// Nur im Editor ausgeblendet, steht nicht in der Datei
    pub hidden: HashSet<ThingId>,
    /// Lässt sich im Bild nicht anklicken
    pub locked: HashSet<ThingId>,
    rev: u64,
}
impl Selection {
    pub fn items(&self) -> &[Item] {
        &self.items
    }
    pub fn primary(&self) -> Option<Item> {
        self.items.last().copied()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn has(&self, i: Item) -> bool {
        self.has.contains(&i)
    }
    /// Ganze Dinge der Auswahl, jedes einmal
    pub fn things(&self) -> Vec<ThingId> {
        let mut seen = HashSet::new();
        self.items.iter().map(|i| i.thing).filter(|t| seen.insert(*t)).collect()
    }
    /// Steigt mit jeder Änderung der Auswahl
    pub fn revision(&self) -> u64 {
        self.rev
    }
    pub fn set(&mut self, items: impl IntoIterator<Item = Item>) {
        let mut has = HashSet::new();
        let new: Vec<Item> = items.into_iter().filter(|i| has.insert(*i)).collect();
        if new != self.items {
            (self.items, self.has) = (new, has);
            self.rev += 1;
        }
    }
    pub fn only(&mut self, i: impl Into<Item>) {
        self.set([i.into()]);
    }
    pub fn clear(&mut self) {
        self.set([]);
    }
    /// Dazunehmen, oder nach hinten stellen, wenn es schon dabei ist
    pub fn add(&mut self, new: impl IntoIterator<Item = Item>) {
        let new: Vec<Item> = new.into_iter().collect();
        let last: HashSet<Item> = new.iter().copied().collect();
        let old: Vec<Item> = self.items.iter().copied().filter(|i| !last.contains(i)).collect();
        self.set(old.into_iter().chain(new));
    }
    pub fn toggle(&mut self, i: Item) {
        if self.has(i) {
            let rest: Vec<Item> = self.items.iter().copied().filter(|x| *x != i).collect();
            self.set(rest);
        } else {
            self.add([i]);
        }
    }
    /// Klick wie überall: allein, mit Umschalt oder Strg dazu und wieder weg
    pub fn click(&mut self, i: Option<Item>, more: bool) {
        match (i, more) {
            (Some(i), true) => self.toggle(i),
            (Some(i), false) => self.only(i),
            (None, true) => {}
            (None, false) => self.clear(),
        }
    }
    /// Vergessen, was es nicht mehr gibt
    pub fn tidy(&mut self, p: &Project) {
        // Zeilen je `[[place]]` nur einmal lesen: Es können Tausende sein, und alle gewählt
        let mut rows: HashMap<ThingId, HashSet<RowId>> = HashMap::new();
        let mut there = |i: &Item| match i.row {
            _ if i.is_part() => p.exists(*i),
            None => p.exists(*i),
            Some(r) => rows.entry(i.thing).or_insert_with(|| p.rows(i.thing).into_iter().collect()).contains(&r),
        };
        let rest: Vec<Item> = self.items.iter().copied().filter(|i| there(i)).collect();
        if rest.len() < self.items.len() {
            self.set(rest);
        }
        self.hover = self.hover.filter(|i| p.exists(*i));
        self.hidden.retain(|t| p.exists(*t));
        self.locked.retain(|t| p.exists(*t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn i(n: u32) -> Item {
        ThingId(n).into()
    }
    #[test]
    fn the_last_click_leads() {
        let mut s = Selection::default();
        s.click(Some(i(1)), false);
        s.click(Some(i(2)), true);
        assert_eq!((s.items(), s.primary()), (&[i(1), i(2)][..], Some(i(2))));
        s.add([i(1)]);
        assert_eq!(s.primary(), Some(i(1)));
        s.click(Some(i(2)), true);
        assert_eq!(s.items(), [i(1)]);
        s.click(None, true);
        assert_eq!(s.len(), 1);
        s.click(None, false);
        assert!(s.is_empty() && !s.has(i(1)));
    }
    #[test]
    fn the_same_selection_is_no_change() {
        let mut s = Selection::default();
        s.set([i(1), i(2), i(1)]);
        let r = s.revision();
        s.set([i(1), i(2)]);
        assert_eq!(s.revision(), r);
    }
}

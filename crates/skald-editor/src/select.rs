use skald_edit::{Item, Project, RowId, ThingId};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Selection {
    items: Vec<Item>,
    has: HashSet<Item>,
    pub hover: Option<Item>,
    pub hidden: HashSet<Item>,
    pub locked: HashSet<Item>,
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
    pub fn things(&self) -> Vec<ThingId> {
        let mut seen = HashSet::new();
        self.items.iter().map(|i| i.thing).filter(|t| seen.insert(*t)).collect()
    }
    pub fn switches(&self) -> HashSet<Item> {
        self.items.iter().map(|i| if i.is_part() { *i } else { i.thing.into() }).collect()
    }
    pub fn is_hidden(&self, i: impl Into<Item>) -> bool {
        within(&self.hidden, i.into())
    }
    pub fn is_locked(&self, i: impl Into<Item>) -> bool {
        within(&self.locked, i.into())
    }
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
    pub fn click(&mut self, i: Option<Item>, more: bool) {
        match (i, more) {
            (Some(i), true) => self.toggle(i),
            (Some(i), false) => self.only(i),
            (None, true) => {}
            (None, false) => self.clear(),
        }
    }
    pub fn tidy(&mut self, p: &Project) {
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
        self.hidden.retain(|i| p.exists(*i));
        self.locked.retain(|i| p.exists(*i));
    }
}
fn within(set: &HashSet<Item>, i: Item) -> bool {
    set.contains(&i) || i.row.is_some() && set.contains(&i.thing.into())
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
    fn a_switch_reaches_what_belongs_to_the_thing() {
        let part = |n: u32, row: u32| Item::row(ThingId(n), RowId(row));
        let mut s = Selection::default();
        s.hidden.insert(i(1));
        s.locked.insert(part(2, 7));
        assert!(s.is_hidden(i(1)) && s.is_hidden(part(1, 3)) && !s.is_hidden(i(2)));
        assert!(s.is_locked(part(2, 7)) && !s.is_locked(part(2, 8)) && !s.is_locked(i(2)));
        s.set([part(3, 1), part(3, 2)]);
        assert_eq!(s.switches(), HashSet::from([i(3)]));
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

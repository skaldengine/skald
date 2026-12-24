//! Beim Server: was befohlen wurde und was dabei herauskam, bis alle Gäste es wissen.
use super::{CHECK, sums::sums};
use crate::{Sim, deed::Deed, share::Wish};
use std::collections::VecDeque;

/// Mehr Bytes wartet niemand nach. Wer so weit zurückliegt, bekommt einen neuen Spielstand
const MOST: usize = 32 << 20;

/// Eine Reihe, die hinten wächst und vorn vergessen wird. Jeder Eintrag behält seine Nummer
#[derive(Debug)]
pub(super) struct Row<T> {
    all: VecDeque<T>,
    first: u64,
}
impl<T> Default for Row<T> {
    fn default() -> Self {
        Self { all: VecDeque::new(), first: 0 }
    }
}
impl<T> Row<T> {
    /// Nummer des nächsten, der kommt
    pub fn end(&self) -> u64 {
        self.first + self.all.len() as u64
    }
    /// `None`: Der Anfang ist schon vergessen
    pub fn since(&self, n: u64) -> Option<impl Iterator<Item = &T>> {
        let k = n.checked_sub(self.first)? as usize;
        Some(self.all.iter().skip(k))
    }
    fn forget(&mut self, before: u64) -> impl Iterator<Item = T> + '_ {
        let n = (before.saturating_sub(self.first) as usize).min(self.all.len());
        self.first += n as u64;
        self.all.drain(..n)
    }
}
#[derive(Debug, Default)]
pub struct Past {
    pub(super) deeds: Row<(u32, Deed)>,
    pub(super) sums: Row<(u32, Vec<u32>)>,
    weight: usize,
}
impl Past {
    pub(crate) fn add(&mut self, tick: u32, d: Deed) {
        self.weight += weight(&d);
        self.deeds.all.push_back((tick, d));
        while self.weight > MOST {
            self.forget(self.deeds.first + 1, 0);
        }
    }
    /// Das alles weiß jeder
    pub(super) fn forget(&mut self, deeds: u64, sums: u64) {
        self.weight -= self.deeds.forget(deeds).map(|d| weight(&d.1)).sum::<usize>();
        self.sums.forget(sums).for_each(drop);
    }
}
/// Bytes, etwa
pub(super) fn weight(d: &Deed) -> usize {
    64 + match d {
        Deed::Write { vals, .. } => vals.len() * 4,
        Deed::Spawn { vals, .. } => vals.len() * 12,
        Deed::Wish(Wish::Send { ids, .. } | Wish::Halt { ids }) => ids.len() * 12,
        Deed::Wish(Wish::Road { points, .. } | Wish::Zone { area: points, .. }) => points.len() * 20,
        Deed::Wish(Wish::Paste { piece, .. }) => piece.len() * 200,
        Deed::Wish(Wish::Tune { recipe, only, .. }) => [recipe, only].into_iter().flatten().map(String::len).sum(),
        _ => 0,
    }
}
impl Sim {
    /// Nach jedem Schritt: Ist eine Prüfsumme fällig?
    pub(crate) fn check(&mut self) {
        let tick = self.clock.tick;
        if self.past.is_some() && tick % CHECK == 0 {
            let all = sums(self);
            if let Some(p) = &mut self.past {
                p.sums.all.push_back((tick, all));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_stay_when_the_beginning_is_forgotten() {
        let mut p = Past::default();
        (0..5).for_each(|k| p.add(k, Deed::Ignite(k)));
        p.forget(3, 0);
        assert_eq!((p.deeds.first, p.deeds.end(), p.weight), (3, 5, 128));
        assert!(p.deeds.since(2).is_none());
        assert_eq!(p.deeds.since(4).unwrap().map(|d| d.0).collect::<Vec<_>>(), [4]);
        assert_eq!(p.deeds.since(5).unwrap().count(), 0);
        // Zu viel auf einmal: Das Älteste geht
        p.add(9, Deed::Write { table: 0, col: 0, rows: 0, vals: vec![0; MOST / 4 - 20] });
        assert_eq!(p.deeds.first, 5);
    }
}

use super::{Entity, NOW, Things};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const UNKNOWN: u64 = 0;
const OTHER: u64 = 1;
const NOTHING: u64 = 2;
static NEXT: AtomicU64 = AtomicU64::new(NOTHING + 1);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::world) enum Sort {
    Plain(u64),
    Other,
    Nothing,
}
pub(in crate::world) fn next() -> u64 {
    NEXT.fetch_add(1, Relaxed)
}
fn is_other(e: &Entity) -> bool {
    e.char.is_some() || e.held.is_some() || e.light.is_some() || e.far > 0.0 || e.is_child()
}
fn sort(e: &Entity) -> Sort {
    if e.model.is_empty() || !e.is_drawn() || e.dissolve >= 1.0 {
        Sort::Nothing
    } else if is_other(e) {
        Sort::Other
    } else {
        Sort::Plain(UNKNOWN)
    }
}
pub(super) fn stamp(e: &Entity) -> u64 {
    match sort(e) {
        Sort::Plain(_) => next(),
        Sort::Other => OTHER,
        Sort::Nothing => NOTHING,
    }
}

impl Things {
    pub(in crate::world) fn sort_at(&self, i: usize) -> Sort {
        match if self.mark[i] & NOW != 0 { UNKNOWN } else { self.still[i] } {
            UNKNOWN => sort(&self.all[i]),
            OTHER => Sort::Other,
            NOTHING => Sort::Nothing,
            stamp => Sort::Plain(stamp),
        }
    }
    pub(in crate::world) fn id_at(&self, i: usize) -> u32 {
        self.ids[i]
    }
    pub(super) fn stamp_strangers(&mut self) {
        if std::mem::take(&mut self.strange) {
            let unknown = self.still.iter_mut().zip(&self.all).filter(|s| *s.0 == UNKNOWN);
            unknown.for_each(|(s, e)| *s = stamp(e));
        }
    }
    pub(crate) fn lent(&mut self) -> &mut [Entity] {
        self.still.fill(UNKNOWN);
        self.strange = true;
        &mut self.all
    }
}

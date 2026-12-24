//! Bänder: vier Plätze je Feld. Eine Ware ist ein Byte, und wer nichts trägt, kostet fast nichts.
use super::{
    Factory, Yard,
    col::*,
    ways::{BEHIND, Exit, Ways},
};
use crate::{
    rule::Stage,
    table::{Data, Table},
};

/// Bits über den Plätzen in MOVED: wer zuletzt an der Reihe war, und ob ein anderer gewartet hat
const LAST: u32 = 8;
const WAIT: u32 = 1 << 10;

pub(super) fn take(t: &mut Table, c: usize) -> Vec<u32> {
    match &mut t.cols[c].data {
        Data::U(v) => std::mem::take(v),
        Data::F(_) => vec![],
    }
}
pub(super) fn give(t: &mut Table, c: usize, v: Vec<u32>) {
    t.cols[c].data = Data::U(v);
}
/// Die Ware auf einem Platz, plus eins
#[inline]
pub fn on(load: u32, slot: u32) -> u32 {
    load >> (8 * slot) & 0xFF
}
/// Spalten der Bänder, solange sie rechnen
struct Run {
    load: Vec<u32>,
    moved: Vec<u32>,
}
impl Factory {
    pub(super) fn run_belts(&mut self, s: &mut Stage) {
        let tick = s.now.tick;
        let t = &mut s.tables[BELTS];
        let mut b = Run { load: take(t, LOAD), moved: take(t, MOVED) };
        let mut passed = take(t, PASSED);
        let only = take(t, ONLY);
        let ways = &self.ways;
        let mut yard = Yard { list: &self.list, m: &mut s.tables[MACHINES], books: &mut self.books };
        for r in &ways.order {
            let r = *r as usize;
            let w = &ways.all[r];
            if tick % w.period != 0 {
                continue;
            }
            let mut l = b.load[r];
            if l == 0 {
                b.moved[r] &= !0xFF;
                continue;
            }
            let good = on(l, 3);
            if good != 0 {
                let gone = if w.splits {
                    ways.split(&mut b, &mut yard, r, good, only[r])
                } else {
                    ways.pass(&mut b, &mut yard, w.outs[0], good)
                };
                if gone {
                    l &= 0x00FF_FFFF;
                    passed[r] += 1;
                }
            }
            let mut moved = 0;
            for k in (0..3).rev() {
                let g = on(l, k);
                if g != 0 && on(l, k + 1) == 0 {
                    l = l & !(0xFF << (8 * k)) | g << (8 * (k + 1));
                    moved |= BEHIND << (2 * (k + 1));
                }
            }
            b.load[r] = l;
            b.moved[r] = b.moved[r] & !0xFF | moved;
        }
        for (m, to) in &ways.spouts {
            if tick % ways.all[to.row].period != 0 || on(b.load[to.row], to.slot) != 0 {
                continue;
            }
            if let Some(g) = yard.offer(*m, tick as usize, |_| true) {
                yard.fetch(*m, g);
                ways.pass(&mut b, &mut yard, *to, g as u32 + 1);
            }
        }
        let t = &mut s.tables[BELTS];
        give(t, LOAD, b.load);
        give(t, MOVED, b.moved);
        give(t, PASSED, passed);
        give(t, ONLY, only);
    }
}
impl Ways {
    /// Weitergeben. `false`: Dort ist kein Platz
    fn pass(&self, b: &mut Run, yard: &mut Yard, to: Exit, good: u32) -> bool {
        match to.table {
            BELTS => {
                let (n, bits) = (to.row, &mut b.moved[to.row]);
                let tee = self.all[n].tee;
                let mine = *bits >> LAST & 3 == to.code;
                if on(b.load[n], to.slot) != 0 {
                    if tee && !mine {
                        *bits |= WAIT;
                    }
                    return false;
                }
                if tee {
                    if mine && *bits & WAIT != 0 {
                        // Der andere war zu kurz gekommen: Dieser Platz ist für ihn
                        *bits &= !WAIT;
                        return false;
                    }
                    *bits = *bits & !(3 << LAST) | to.code << LAST;
                }
                b.load[n] |= good << (8 * to.slot);
                *bits = *bits & !(3 << (2 * to.slot)) | to.code << (2 * to.slot);
                true
            }
            MACHINES => {
                let g = good as usize - 1;
                let ok = yard.wants(to.row, g);
                if ok {
                    yard.bring(to.row, g);
                }
                ok
            }
            _ => false,
        }
    }
    /// Reihum. Mit einer Ware in `only` geht diese geradeaus und alles andere zur Seite
    fn split(&self, b: &mut Run, yard: &mut Yard, r: usize, good: u32, only: u32) -> bool {
        let last = b.moved[r] >> LAST & 3;
        for k in 1..=3 {
            let k = (last + k) % 3;
            if only != 0 && (good == only) != (k == 0) {
                continue;
            }
            if self.pass(b, yard, self.all[r].outs[k as usize], good) {
                b.moved[r] = b.moved[r] & !(3 << LAST) | k << LAST;
                return true;
            }
        }
        false
    }
}

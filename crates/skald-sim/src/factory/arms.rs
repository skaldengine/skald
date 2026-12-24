//! Greifer: nehmen hinten ein Stück und legen es vorn ab. Einer nimmt nur, was vorn gebraucht wird.
use super::{
    Factory, Yard,
    belts::{give, on, take},
    col::*,
};
use crate::rule::Stage;

/// Was ein Greifer erreicht: Tabelle und Zeile, Tabelle 0 = nichts
pub type End = (usize, usize);

/// Von welchem Platz eines Bandes er zuerst nimmt, und auf welchen er zuerst legt
const FROM_SLOT: [u32; 4] = [2, 1, 3, 0];
const TO_SLOT: [u32; 4] = [1, 2, 0, 3];

/// Bänder, solange Greifer daran arbeiten
struct Belt {
    load: Vec<u32>,
    moved: Vec<u32>,
}
impl Belt {
    fn has_room(&self, r: usize) -> bool {
        TO_SLOT.iter().any(|k| on(self.load[r], *k) == 0)
    }
    fn put(&mut self, r: usize, good: u32) -> bool {
        let Some(k) = TO_SLOT.iter().find(|k| on(self.load[r], **k) == 0) else { return false };
        self.load[r] |= good << (8 * k);
        self.moved[r] &= !(3 << (2 * k));
        true
    }
    fn find(&self, r: usize, good: impl Fn(usize) -> bool) -> Option<usize> {
        let all = FROM_SLOT.iter().filter_map(|k| (on(self.load[r], *k) as usize).checked_sub(1));
        all.into_iter().find(|g| good(*g))
    }
    fn pick(&mut self, r: usize, g: usize) {
        if let Some(k) = FROM_SLOT.iter().find(|k| on(self.load[r], **k) == g as u32 + 1) {
            self.load[r] &= !(0xFF << (8 * k));
            self.moved[r] &= !(3 << (2 * k));
        }
    }
}
impl Factory {
    /// Was hinten und vorn an jedem Greifer steht
    pub(super) fn reach_out(&mut self, s: &Stage) {
        let t = &s.tables[ARMS];
        self.hands = vec![[(0, 0); 2]; t.rows()];
        for r in t.each() {
            let (cell, turn) = (t.u(CELL)[r] as usize, t.u(TURN)[r]);
            let far = self.list.parts[t.u(KIND)[r] as usize].desc.far();
            let end = |dir: u32| {
                let hit = self.grid.far(cell, dir & 3, far).and_then(|c| self.grid.at(c));
                hit.filter(|h| [BELTS, MACHINES].contains(&h.0)).unwrap_or((0, 0))
            };
            self.hands[r] = [end(turn + 2), end(turn)];
        }
    }
    pub(super) fn swing(&mut self, s: &mut Stage) {
        if s.tables[ARMS].count() == 0 {
            return;
        }
        let tick = s.now.tick;
        let mut belt = Belt { load: take(&mut s.tables[BELTS], LOAD), moved: take(&mut s.tables[BELTS], MOVED) };
        let (low, high) = s.tables.split_at_mut(MACHINES);
        let t = &mut low[ARMS];
        let mut yard = Yard { list: &self.list, m: &mut high[0], books: &mut self.books };
        let rows: Vec<usize> = t.each().filter(|r| tick >= t.u(UNTIL)[*r]).collect();
        for r in rows {
            let [from, to] = self.hands[r];
            let mut state = t.u(STATE)[r];
            let p = &self.list.parts[t.u(KIND)[r] as usize];
            let part = if p.desc.power > 0.0 { self.power.share(self.power.arms[r]) } else { 1.0 };
            // Mit halbem Strom halb so schnell
            let long = |part: f32| (p.period as f32 / part.max(0.05)).ceil() as u32;
            if state == CARRIES || state == HOLDS {
                let hand = t.u(HAND)[r];
                let done = match to {
                    (BELTS, b) => belt.put(b, hand),
                    (MACHINES, m) if hand > 0 && yard.wants(m, hand as usize - 1) => {
                        yard.bring(m, hand as usize - 1);
                        true
                    }
                    _ => hand == 0,
                };
                state = if done { RETURNS } else { HOLDS };
                if done {
                    (t.u_mut(HAND)[r], t.u_mut(SINCE)[r], t.u_mut(UNTIL)[r]) = (0, tick, tick + long(part));
                    t.u_mut(GAVE)[r] += 1;
                }
                t.u_mut(STATE)[r] = state;
                continue;
            }
            state = REACHES;
            if part > 0.0 {
                let only = t.u(ONLY)[r];
                let good = |g: usize| {
                    let there = match to {
                        (BELTS, b) => belt.has_room(b) && !self.list.flows[g],
                        (MACHINES, m) => yard.wants(m, g),
                        _ => false,
                    };
                    there && (only == 0 || only == g as u32 + 1)
                };
                let g = match from {
                    (BELTS, b) => belt.find(b, good),
                    (MACHINES, m) => yard.offer(m, t.u(GAVE)[r] as usize, good),
                    _ => None,
                };
                if let Some(g) = g {
                    match from {
                        (BELTS, b) => belt.pick(b, g),
                        (_, m) => yard.fetch(m, g),
                    }
                    (t.u_mut(HAND)[r], t.u_mut(SINCE)[r]) = (g as u32 + 1, tick);
                    t.u_mut(UNTIL)[r] = tick + long(part);
                    state = CARRIES;
                }
            }
            t.u_mut(STATE)[r] = state;
        }
        give(&mut s.tables[BELTS], LOAD, belt.load);
        give(&mut s.tables[BELTS], MOVED, belt.moved);
    }
}

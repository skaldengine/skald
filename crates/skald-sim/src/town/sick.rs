//! Krankheiten: Wer mit einem Kranken in einem Raum ist, kann sich anstecken. Zählt jede Stunde.
use super::*;

impl Town {
    pub(super) fn infect(&mut self, s: &mut Stage) {
        if self.list.sick.is_empty() || s.tables[PEOPLE].count() == 0 {
            return;
        }
        let now = self.now.tick;
        let t = &s.tables[PEOPLE];
        let ill: Vec<usize> = t.each().filter(|r| t.u(SICK)[*r] > 0).collect();
        for (k, sick) in self.list.sick.clone().into_iter().enumerate() {
            let d = &sick.1;
            let dice = self.dice(s, 0x51C + k as u32);
            // Jemand bringt es mit
            if dice.f(0) < d.per_year / (self.now.year * 24.0) {
                let n = s.tables[PEOPLE].rows();
                let first = dice.pick(1, n);
                if let Some(r) = (first..n).chain(0..first).find(|r| s.tables[PEOPLE].is_live(*r)) {
                    self.fall_ill(s, r, k);
                    self.tell(s, "sick", PEOPLE, r);
                }
            }
            let mine: Vec<usize> =
                ill.iter().copied().filter(|r| s.tables[PEOPLE].u(SICK)[*r] == k as u32 + 1).collect();
            let mut rooms: Vec<usize> = vec![];
            for r in &mine {
                if s.tables[PEOPLE].u(EDGE)[*r] == 0 {
                    rooms.extend(self.house(s, PEOPLE, *r, PLACE));
                }
            }
            rooms.sort_unstable();
            for same in rooms.chunk_by(|a, b| a == b) {
                let h = same[0];
                let healer = sick.2.is_some_and(|t| self.tagged[t].rows.binary_search(&(h as u32)).is_ok());
                // Wer sich auskennt, steckt sich seltener an
                let safe = (1.0 - d.catch * if healer { 0.2 } else { 1.0 }).clamp(0.0, 1.0);
                let safe = crate::exact::powi(safe, same.len() as u32);
                for r in self.inside[h].clone() {
                    let t = &s.tables[PEOPLE];
                    let well = t.u(SICK)[r as usize] == 0 && t.u(IMMUNE)[r as usize] <= now;
                    if well && dice.then(7).f(r) > safe {
                        self.fall_ill(s, r as usize, k);
                    }
                }
            }
            for r in mine {
                let t = &mut s.tables[PEOPLE];
                let there = t.u(EDGE)[r] == 0 && sick.2.is_some();
                let healer = there
                    && self
                        .house(s, PEOPLE, r, PLACE)
                        .is_some_and(|h| self.tagged[sick.2.unwrap()].rows.binary_search(&(h as u32)).is_ok());
                let t = &mut s.tables[PEOPLE];
                if healer {
                    t.u_mut(SICK_UNTIL)[r] = t.u(SICK_UNTIL)[r].saturating_sub(self.now.per_hour * 2);
                }
                let hourly = d.deadly / (d.days * 24.0).max(1.0) * if healer { 0.3 } else { 1.0 };
                if t.u(SICK_UNTIL)[r] <= now {
                    t.u_mut(SICK)[r] = 0;
                    t.u_mut(IMMUNE)[r] = now + (d.immune * self.now.per_day as f32) as u32;
                } else if dice.then(8).f(r as u32) < hourly {
                    self.die(s, r, "died");
                }
            }
        }
    }
    pub fn fall_ill(&mut self, s: &mut Stage, r: usize, k: usize) {
        let long = self.list.sick[k].1.days * self.dice(s, 0x51D).range(r as u32, 0.7, 1.3);
        let t = &mut s.tables[PEOPLE];
        t.u_mut(SICK)[r] = k as u32 + 1;
        t.u_mut(SICK_UNTIL)[r] = self.now.tick + (long * self.now.per_day as f32) as u32;
    }
}

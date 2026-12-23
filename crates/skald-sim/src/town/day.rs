//! Der Tag eines Menschen: Wohin jetzt, und bis wann? Gefragt wird nur, wenn etwas zu Ende ist.
use super::*;
use crate::desc::PlanDesc;

/// Stunden von `a` bis `b`, über Mitternacht hinweg
fn until(a: f32, b: f32) -> f32 {
    (b - a).rem_euclid(24.0)
}
fn within(h: f32, w: [f32; 2]) -> bool {
    until(w[0], h) < until(w[0], w[1])
}
impl Town {
    /// Etwas ist zu Ende: ein Stück Weg, die Arbeit, der Schlaf
    pub(super) fn wake(&mut self, s: &mut Stage, r: usize) {
        if s.tables[PEOPLE].u(EDGE)[r] != 0 {
            if self.go_on(s, PEOPLE, r) {
                self.arrive(s, r);
            }
            return;
        }
        self.pay(s, r);
        self.decide(s, r);
    }
    pub(super) fn habits(&self, age: f32, luck: u32) -> Option<&(PlanDesc, Option<usize>)> {
        let mut own = (luck.wrapping_mul(0x9E37_79B1) >> 22) as f32 / 1024.0;
        self.list.plans.iter().filter(|p| age >= p.0.age[0] && age < p.0.age[1] + 1.0).find(|p| {
            // Zwei Pläne für je drei von zehn: Der zweite nimmt drei aus denen, die übrig sind
            let mine = own < p.0.share;
            own -= p.0.share;
            mine
        })
    }
    /// Wo jemand ist, sonst zu Hause
    pub(crate) fn here(&self, s: &Stage, r: usize) -> Option<usize> {
        self.house(s, PEOPLE, r, PLACE).or_else(|| self.house(s, PEOPLE, r, HOME))
    }
    pub(crate) fn decide(&mut self, s: &mut Stage, r: usize) {
        let Some(here) = self.here(s, r) else {
            // Ohne Dach: in einer Stunde noch einmal sehen
            self.ring(s, PEOPLE, r, self.now.tick + self.now.per_hour);
            return;
        };
        let t = &s.tables[PEOPLE];
        let (age, luck) = (t.f(crate::table::AGE)[r], t.u(LUCK)[r]);
        let home = self.house(s, PEOPLE, r, HOME);
        // Der eine ist früh dran, der andere spät
        let own = ((luck >> 12 & 255) as f32 / 255.0 - 0.5) * 0.8;
        let hour = (self.now.hour + own).rem_euclid(24.0);
        if t.u(SICK)[r] > 0 {
            return self.stay_ill(s, r, here, home);
        }
        let plan = self.habits(age, luck).map(|p| (p.0.work, p.0.sleep, p.1));
        let (work, sleep, at) = plan.unwrap_or_else(|| {
            let d = PlanDesc::default();
            (d.work, d.sleep, None)
        });
        let job = match at {
            Some(tag) => self.closest(s, here, &self.tagged[tag], |_| true),
            None => self.house(s, PEOPLE, r, JOB),
        };
        let mut free = 24.0f32;
        if let Some((w, job)) = work.zip(job) {
            let way = self.hours(s, PEOPLE, here, job);
            let does = if at.is_some() { LEARNS } else { WORKS };
            let left = until(hour, w[0]);
            if within(hour, w) && until(hour, w[1]) > way + 0.5 {
                return self.go(s, r, here, job, does, 0, until(hour, w[1]));
            }
            if left <= way + 0.15 {
                return self.go(s, r, here, job, does, 0, left + until(w[0], w[1]));
            }
            free = free.min(left - way);
        }
        if within(hour, sleep) {
            let to = home.unwrap_or(here);
            return self.go(s, r, here, to, SLEEPS, 0, until(hour, sleep[1]).min(free));
        }
        free = free.min(until(hour, sleep[0]));
        if age >= 5.0 && free > 0.6 && self.seek(s, r, here, home, free) {
            return;
        }
        // Erst ein Stück des Abends, dann noch einmal überlegen
        let d = self.dice(s, 0xDA1).range(r as u32, 0.6, 1.4);
        self.go(s, r, here, home.unwrap_or(here), AT_HOME, 0, free.min(d).max(0.05));
    }
    fn stay_ill(&mut self, s: &mut Stage, r: usize, here: usize, home: Option<usize>) {
        let kind = s.tables[PEOPLE].u(SICK)[r] as usize - 1;
        let healer = self.list.sick[kind].2.and_then(|tag| {
            let room = |h: usize| self.has_room(s, h, r);
            self.closest(s, here, &self.tagged[tag], room)
        });
        let to = healer.or(home).unwrap_or(here);
        self.go(s, r, here, to, ILL, 0, 6.0);
    }
    /// Freie Zeit: das dringendste Bedürfnis, einkaufen, spazieren. `false` = nichts davon
    fn seek(&mut self, s: &mut Stage, r: usize, here: usize, home: Option<usize>, free: f32) -> bool {
        let t = &s.tables[PEOPLE];
        let (age, dice) = (t.f(crate::table::AGE)[r], self.dice(s, 0x5EE));
        let mut best: Option<(f32, usize, usize)> = None;
        for (k, n) in self.list.needs.iter().enumerate() {
            let Some(tag) = n.at.filter(|_| age >= n.desc.from && age < n.desc.until) else { continue };
            let level = t.f(NEEDS + k)[r];
            let urgent = (0.7 - level) * n.desc.weight.max(0.1);
            if urgent <= 0.0 || best.is_some_and(|b| b.0 >= urgent) || t.f(MONEY)[r] < n.desc.price {
                continue;
            }
            let open = |h: usize| self.is_open(s, h) && self.has_room(s, h, r);
            if let Some(h) = self.closest(s, here, &self.tagged[tag], open) {
                if self.hours(s, PEOPLE, here, h) + 0.3 < free {
                    best = Some((urgent, k, h));
                }
            }
        }
        if age >= 12.0 {
            if let Some((k, shop)) = home.and_then(|h| self.missing(s, h, here)) {
                if best.is_none_or(|b| b.0 < 0.5) && self.hours(s, PEOPLE, here, shop) + 0.2 < free {
                    let far = self.now.tick + self.now.per_hour * 3;
                    s.tables[HOUSES].u_mut(SHOPPER)[home.unwrap()] = far;
                    self.go(s, r, here, shop, SHOPS, k as u32 + 1, 0.25);
                    return true;
                }
            }
        }
        if let Some((_, k, h)) = best {
            let long = self.list.needs[k].desc.hours * dice.range(r as u32, 0.8, 1.2);
            self.go(s, r, here, h, VISITS, k as u32 + 1, long.min(free));
            return true;
        }
        if !self.list.likes.is_empty() && dice.then(1).f(r as u32) < 0.35 {
            let tag = self.list.likes[dice.then(2).pick(r as u32, self.list.likes.len())];
            let g = &self.tagged[tag];
            if let Some(h) = self.closest(s, here, g, |h| self.is_open(s, h) && self.has_room(s, h, r)) {
                self.go(s, r, here, h, STROLLS, 0, dice.then(4).range(r as u32, 0.4, 1.5).min(free));
                return true;
            }
        }
        false
    }
    pub(crate) fn is_open(&self, s: &Stage, h: usize) -> bool {
        let o = self.works(s, h).desc.open;
        (o[1] - o[0] >= 24.0 || within(self.now.hour, o)) && s.tables[HOUSES].f(BURNING)[h] == 0.0
    }
    fn has_room(&self, s: &Stage, h: usize, r: usize) -> bool {
        let t = &s.tables[HOUSES];
        t.u(VISITORS)[h] + t.u(COMING)[h] < self.works(s, h).desc.room
            || self.inside[h].binary_search(&(r as u32)).is_ok()
    }
    /// Jede Stunde neu gezählt: Wer unterwegs etwas anderes vorhat, hält so keinen Platz frei
    pub(super) fn count_coming(&self, s: &mut Stage) {
        let mut n = vec![0; s.tables[HOUSES].rows()];
        let p = &s.tables[PEOPLE];
        for r in p.each().filter(|r| p.u(EDGE)[*r] != 0 && p.u(DOING)[*r] == VISITS) {
            self.house(s, PEOPLE, r, PLACE).into_iter().for_each(|h| n[h] += 1);
        }
        s.tables[HOUSES].u_mut(COMING).copy_from_slice(&n);
    }
    /// Das nächste Haus einer Gruppe, für das `good` gilt
    pub(crate) fn closest(&self, s: &Stage, from: usize, g: &Group, good: impl Fn(usize) -> bool) -> Option<usize> {
        let p = self.at(s, HOUSES, from);
        let live = |h: usize| s.tables[HOUSES].is_live(h);
        let mut reach = 150.0;
        while !g.rows.is_empty() {
            let mut best: Option<(f32, usize)> = None;
            let all = reach > 4000.0;
            g.spots.each(p, if all { 1e5 } else { reach }, |h, _, d| {
                // Näher als die Luftlinie geht nicht
                let h = h as usize;
                if best.is_some_and(|b| d.sqrt() * 0.7 > b.0) || !live(h) || !good(h) {
                    return;
                }
                let way = self.far(s, from, h);
                if best.is_none_or(|b| (way, h) < b) {
                    best = Some((way, h));
                }
            });
            if best.is_some() || all {
                return best.map(|b| b.1);
            }
            reach *= 2.5;
        }
        None
    }
    /// Zum Haus `to` gehen und dort so viele Stunden etwas tun. Ist man schon da, fängt es gleich an
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn go(&mut self, s: &mut Stage, r: usize, here: usize, to: usize, does: u32, why: u32, hours: f32) {
        let stay = self.now.tick + ((hours * self.now.per_hour as f32) as u32).max(1);
        let same = here == to && s.tables[PEOPLE].u(EDGE)[r] == 0;
        let was = s.tables[PEOPLE].u(DOING)[r];
        let t = &mut s.tables[PEOPLE];
        (t.u_mut(DOING)[r], t.u_mut(WHY)[r], t.u_mut(STAY)[r]) = (does, why, stay);
        if same && self.inside[here].binary_search(&(r as u32)).is_ok() {
            if was != does || does == WORKS {
                self.begin(s, r, here);
            } else if does == AT_HOME {
                self.eat(s, r, here);
            }
            self.ring(s, PEOPLE, r, stay);
            return;
        }
        self.step_out(s, r);
        if does == VISITS {
            s.tables[HOUSES].u_mut(COMING)[to] += 1;
        }
        self.set_out(s, PEOPLE, r, here, to);
    }
    /// Das Haus verlassen
    pub(crate) fn step_out(&mut self, s: &mut Stage, r: usize) {
        let Some(h) = self.house(s, PEOPLE, r, PLACE) else { return };
        if self.inside[h].binary_search(&(r as u32)).is_ok() {
            take_out(&mut self.inside[h], r);
            if s.tables[PEOPLE].u(HOME)[r] != s.tables[HOUSES].id(h).0 {
                let v = &mut s.tables[HOUSES].u_mut(VISITORS)[h];
                *v = v.saturating_sub(1);
            }
        }
    }
    /// Angekommen
    pub(crate) fn arrive(&mut self, s: &mut Stage, r: usize) {
        s.tables[PEOPLE].u_mut(EDGE)[r] = 0;
        let Some(h) = self.house(s, PEOPLE, r, PLACE) else {
            // Unterwegs abgerissen: nach Hause
            let home = self.house(s, PEOPLE, r, HOME);
            s.tables[PEOPLE].u_mut(PLACE)[r] = home.map_or(0, |h| s.tables[HOUSES].id(h).0);
            home.into_iter().for_each(|h| self.enter(s, r, h));
            return self.ring(s, PEOPLE, r, self.now.tick + 1);
        };
        if s.tables[PEOPLE].u(DOING)[r] == VISITS {
            let c = &mut s.tables[HOUSES].u_mut(COMING)[h];
            *c = c.saturating_sub(1);
        }
        self.enter(s, r, h);
        self.begin(s, r, h);
        let stay = s.tables[PEOPLE].u(STAY)[r].max(self.now.tick + self.now.per_hour / 12);
        self.ring(s, PEOPLE, r, stay);
    }
    pub(crate) fn enter(&mut self, s: &mut Stage, r: usize, h: usize) {
        put_in(&mut self.inside[h], r);
        if s.tables[PEOPLE].u(HOME)[r] != s.tables[HOUSES].id(h).0 {
            s.tables[HOUSES].u_mut(VISITORS)[h] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn over_midnight() {
        assert!(within(23.0, [22.0, 6.0]) && within(3.0, [22.0, 6.0]) && !within(7.0, [22.0, 6.0]));
        assert!(within(8.0, [7.0, 17.0]) && !within(17.5, [7.0, 17.0]));
        assert_eq!(until(23.0, 6.0), 7.0);
    }
}

//! Betriebe, jede Stunde einmal: das einträglichste Rezept, bestellen, was fehlt, und einmal am Tag abrechnen.
use super::{home::MARGIN, *};

impl Town {
    pub(super) fn business(&mut self, s: &mut Stage, h: usize) {
        let w = self.works_of(s, h);
        let hour = self.now.tick / self.now.per_hour;
        self.worth(s, h, &w);
        if s.tables[HOUSES].f(BURNING)[h] > 0.0 {
            return;
        }
        if !w.recipes.is_empty() {
            self.produce(s, h, &w);
        }
        for g in 0..self.list.goods.len() {
            let rot = self.list.spoils[g] / 24.0;
            if rot > 0.0 {
                let v = &mut s.tables[HOUSES].f_mut(self.list.stock(g))[h];
                let lost = *v * rot;
                *v -= lost;
                self.books.lost[g] += lost as f64;
            }
        }
        self.order(s, h, &w);
        self.stock_in(s, h, &w);
        if w.gate {
            self.export(s, h, &w);
        }
        if hour % 24 == h as u32 % 24 && (w.trades() || w.desc.upkeep > 0.0) {
            self.settle_up(s, h, &w);
        }
    }
    /// Was ein Rezept je Durchgang einbringt
    pub(crate) fn margin(&self, r: usize) -> f32 {
        let sum = |v: &[(usize, f32)], k: f32| v.iter().map(|(g, n)| self.books.prices[*g] * n * k).sum::<f32>();
        let r = &self.list.recipes[r];
        sum(&r.makes, 1.0 - MARGIN) - sum(&r.from, 1.0 - MARGIN)
    }
    /// So viele Durchgänge gehen mit dem, was da ist, und bis die Lager voll sind
    fn possible(&self, s: &Stage, h: usize, w: &Works, r: usize) -> f32 {
        let (t, r) = (&s.tables[HOUSES], &self.list.recipes[r]);
        let from = r.from.iter().map(|(g, n)| t.f(self.list.stock(*g))[h] / n.max(1e-6));
        let room = r.makes.iter().map(|(g, n)| (w.store[*g] - t.f(self.list.stock(*g))[h]).max(0.0) / n.max(1e-6));
        from.chain(room).fold(f32::MAX, f32::min)
    }
    fn produce(&mut self, s: &mut Stage, h: usize, w: &Works) {
        let t = &s.tables[HOUSES];
        let hands = if w.desc.workers == 0 { 1.0 } else { t.u(PRESENT)[h] as f32 / w.desc.workers as f32 };
        let power = hands.min(1.0) * t.f(SERVED)[h];
        // Einträglich je Stunde, und nur, was gerade geht
        let mut best: Option<(f32, usize, f32)> = None;
        for r in &w.recipes {
            let (can, gain) = (self.possible(s, h, w, *r), self.margin(*r) / self.list.recipes[*r].hours);
            let gain = if can > 0.01 { gain } else { gain - 1e6 };
            if best.is_none_or(|b| gain > b.0) {
                best = Some((gain, *r, can));
            }
        }
        let Some((_, k, can)) = best else { return };
        let r = self.list.recipes[k].clone();
        let run = (power / r.hours).min(can).max(0.0);
        let t = &mut s.tables[HOUSES];
        t.u_mut(RECIPE)[h] = k as u32 + 1;
        if hands > 0.0 {
            let busy = &mut t.f_mut(BUSY)[h];
            *busy += ((run * r.hours / hands.min(1.0)).min(1.0) - *busy) * 0.15;
        }
        if run <= 0.0 {
            return;
        }
        for (g, n) in &r.from {
            let v = &mut t.f_mut(self.list.stock(*g))[h];
            let take = (n * run).min(*v);
            *v -= take;
            self.books.used[*g] += take as f64;
            self.books.wished[*g] += take;
        }
        for (g, n) in &r.makes {
            t.f_mut(self.list.stock(*g))[h] += n * run;
            self.books.made[*g] += (n * run) as f64;
        }
    }
    /// Vorräte auffüllen
    fn order(&mut self, s: &mut Stage, h: usize, w: &Works) {
        for g in w.buys.iter().copied() {
            let t = &s.tables[HOUSES];
            let have = t.f(self.list.stock(g))[h] + t.f(self.list.coming(g))[h];
            let want = w.store[g] * 0.8 - have;
            let load = self.holds();
            // Erst wenn es sich lohnt, dafür einen Karren zu schicken
            if want < (w.store[g] * 0.3).min(load * 0.5) {
                continue;
            }
            // Für alle Zutaten soll Geld bleiben
            let cash = t.f(CASH)[h] / w.buys.len() as f32;
            let price = self.books.prices[g] * (1.0 - MARGIN);
            let n = want.min(load).min(cash.max(0.0) / price * 1.5);
            if n > 0.5 {
                self.send_for(s, h, g, n);
            }
        }
    }
    /// Waren nach draußen, wenn dort mehr gezahlt wird
    fn export(&mut self, s: &mut Stage, h: usize, _: &Works) {
        let most = self.desc.trade.as_ref().map_or(0.0, |t| t.most);
        for g in 0..self.list.goods.len() {
            let price = self.list.buys_out[g];
            if price <= 0.0 || self.books.prices[g] * (1.0 - MARGIN) > price {
                continue;
            }
            // So viele Karren, wie der Handel des Tages in einer Stunde braucht
            let mut left = (most - self.books.traded[g]).min(most / 8.0);
            while left > 1.0 {
                let n = left.min(self.holds());
                if !self.send_for(s, h, g, n) {
                    break;
                }
                self.books.traded[g] += n;
                left -= n;
            }
        }
    }
    /// Einmal am Tag: Unterhalt, Gewinn, und ob es sich noch lohnt
    fn settle_up(&mut self, s: &mut Stage, h: usize, w: &Works) {
        let d = &w.desc;
        if d.public {
            self.books.town("upkeep", -d.upkeep as f64);
            self.books.flow("upkeep", -d.upkeep);
            s.tables[HOUSES].u_mut(WANTS)[h] =
                if self.books.money > self.books.reserve as f64 { d.workers } else { d.workers.div_ceil(2) };
            self.hand_over(s, h, w);
            return;
        }
        let wages = self.books.wage * d.workers as f32;
        let t = &mut s.tables[HOUSES];
        let rent = d.upkeep.min(t.f(CASH)[h].max(0.0));
        t.f_mut(CASH)[h] -= rent;
        self.books.town("ground rent", rent as f64);
        let cash = t.f(CASH)[h];
        // Was nicht für Löhne und Zutaten gebraucht wird, bekommen die, die hier arbeiten
        let goods = w.buys.iter().chain(&w.keeps);
        let store: f32 = goods.map(|g| self.books.prices[*g] * w.store[*g] * 0.8).sum();
        let keep = wages * 6.0 + store + d.upkeep * 3.0;
        let staff = self.staff[h].clone();
        if cash > keep && !staff.is_empty() {
            let gain = (cash - keep) * 0.35;
            s.tables[HOUSES].f_mut(CASH)[h] -= gain;
            let tax = gain * self.people.tax;
            self.books.town("tax on profits", tax as f64);
            let each = (gain - tax) / staff.len() as f32;
            staff.iter().for_each(|r| s.tables[PEOPLE].f_mut(MONEY)[*r as usize] += each);
        }
        // Volle Lager: weniger Leute. Kein Geld: nur noch die nötigsten
        let t = &s.tables[HOUSES];
        let full = !w.makes.is_empty() && w.makes.iter().all(|g| t.f(self.list.stock(*g))[h] > w.store[*g] * 0.93);
        let poor = cash < wages * 0.5;
        let share = if poor {
            0.34
        } else if full {
            0.5
        } else {
            1.0
        };
        let want = ((d.workers as f32 * share).ceil() as u32).min(d.workers);
        s.tables[HOUSES].u_mut(WANTS)[h] = want;
        if let (true, Some(r)) = (staff.len() as u32 > want, staff.last()) {
            self.quit(s, *r as usize);
        }
        let days = &mut s.tables[HOUSES].u_mut(BROKE)[h];
        *days = if poor { *days + 1 } else { 0 };
        if *days >= 4 {
            self.rescue(s, h, w, keep);
        }
    }
    /// Seit Tagen kein Geld: Wer noch Gewinn verspricht, findet jemanden, der etwas hineinsteckt. Sonst ist Schluss
    fn rescue(&mut self, s: &mut Stage, h: usize, w: &Works, keep: f32) {
        s.tables[HOUSES].u_mut(BROKE)[h] = 1;
        let wages = self.books.wage * w.desc.workers as f32 / 10.0;
        let gain = |r: &usize| self.margin(*r) / self.list.recipes[*r].hours;
        let best = w.recipes.iter().map(gain).fold(f32::MIN, f32::max);
        let sells = !(w.sells.is_empty() && w.keeps.is_empty()) && w.recipes.is_empty();
        if best > wages || sells && s.tables[HOUSES].f(BUSY)[h] >= 0.0 && s.tables[HOUSES].f(DAMAGE)[h] < 1.0 {
            let put = keep * 0.5;
            s.tables[HOUSES].f_mut(CASH)[h] += put;
            self.books.flow("invested", put);
            return;
        }
        self.tell(s, "broke", HOUSES, h);
        if s.tables[HOUSES].u(GROWN)[h] == 1 {
            self.take_down(s, h);
        }
    }
    /// Geld, mit dem ein Betrieb anfängt
    pub(crate) fn capital(&self, w: &Works) -> f32 {
        if w.desc.public || !w.trades() {
            return 0.0;
        }
        let goods = w.buys.iter().chain(&w.keeps);
        let store: f32 = goods.map(|g| self.books.prices[*g] * w.store[*g]).sum();
        self.books.wage * w.desc.workers as f32 * 6.0 + store
    }
    /// Lage: wie gern man hier wäre
    fn worth(&mut self, s: &mut Stage, h: usize, w: &Works) {
        if w.likes.is_empty() {
            return;
        }
        let p = self.at(s, HOUSES, h);
        let c = &s.tables[crate::rule::CELLS];
        let v: f32 = w.likes.iter().map(|(l, k)| s.ground.smooth(c.f(*l), p) * k).sum();
        s.tables[HOUSES].f_mut(VALUE)[h] = v;
    }
    /// Was Häuser an ihre Umgebung abgeben. Jedes kommt alle acht Schritte dran
    pub(super) fn smoke(&mut self, s: &mut Stage) {
        if self.list.works.iter().all(|w| w.spreads.is_empty()) {
            return;
        }
        let (dt, g) = (self.now.dt * 8.0, s.ground);
        for h in (self.now.tick as usize % 8..s.tables[HOUSES].rows()).step_by(8) {
            let t = &s.tables[HOUSES];
            if !t.is_live(h) {
                continue;
            }
            let w = &self.list.works[t.u(KIND)[h] as usize];
            // Ein Betrieb raucht, wenn darin gearbeitet wird
            let on = if w.desc.workers > 0 && !w.desc.public { (t.u(PRESENT)[h] > 0) as u32 as f32 } else { 1.0 };
            let p = Vec2::new(t.f(X)[h], t.f(Z)[h]);
            for (l, much, r) in w.spreads.iter().copied() {
                let v = s.tables[crate::rule::CELLS].f_mut(l);
                if r <= g.cell {
                    v[g.at(p.x, p.y)] += much * on * dt;
                } else {
                    g.within(p, r).for_each(|(c, d)| v[c] += much * on * dt * (1.0 - d / r));
                }
            }
        }
    }
}

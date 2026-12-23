//! Haushalt: Bedürfnisse werden leer, zu Hause wird gegessen, was da ist, und eingekauft, was fehlt. Lohn gibt es
//! nach der Arbeit.
use super::*;
use rayon::prelude::*;

/// Alle so viele Schritte werden Bedürfnisse leerer
const PAUSE: u32 = 16;
/// Vorrat, den ein Haushalt anlegt, in Tagen
const STOCKED: f32 = 3.0;
/// Was ein Laden behält
pub const MARGIN: f32 = 0.15;

impl Town {
    pub(super) fn hunger(&mut self, s: &mut Stage) {
        if self.now.tick % PAUSE != 0 {
            return;
        }
        let per = PAUSE as f32 / self.now.per_day as f32;
        for (k, n) in self.list.needs.iter().enumerate() {
            let less = per / n.desc.lasts.max(0.01);
            s.tables[PEOPLE].f_mut(NEEDS + k).par_chunks_mut(8192).with_min_len(4).for_each(|v| {
                v.iter_mut().for_each(|x| *x = (*x - less).max(0.0));
            });
        }
    }
    /// Einheiten, die es braucht, um ganz satt zu sein
    fn meal(&self, k: usize) -> f32 {
        let n = &self.list.needs[k].desc;
        n.amount * n.lasts
    }
    pub(super) fn eat(&mut self, s: &mut Stage, r: usize, home: usize) {
        let age = s.tables[PEOPLE].f(crate::table::AGE)[r];
        for k in 0..self.list.needs.len() {
            let n = &self.list.needs[k];
            let level = s.tables[PEOPLE].f(NEEDS + k)[r];
            if n.goods.is_empty() || level > 0.75 {
                continue;
            }
            if age < n.desc.from || age >= n.desc.until {
                s.tables[PEOPLE].f_mut(NEEDS + k)[r] = 1.0;
                continue;
            }
            let want = (1.0 - level) * self.meal(k);
            let mut left = want;
            for g in n.goods.clone() {
                let have = &mut s.tables[HOUSES].f_mut(self.list.stock(g))[home];
                let bite = left.min(*have);
                *have -= bite;
                left -= bite;
                self.books.eaten[g] += bite as f64;
                self.books.wished[g] += bite;
            }
            // Was fehlt, treibt den Preis
            if left > 0.0 {
                self.books.wished[self.list.needs[k].goods[0]] += left * 0.25;
            }
            s.tables[PEOPLE].f_mut(NEEDS + k)[r] = 1.0 - left / self.meal(k).max(1e-6);
        }
    }
    /// Was einem Haushalt fehlt und welcher Laden es hat
    pub(super) fn missing(&self, s: &Stage, home: usize, from: usize) -> Option<(usize, usize)> {
        let t = &s.tables[HOUSES];
        if t.u(SHOPPER)[home] > self.now.tick {
            return None;
        }
        let heads = t.u(RESIDENTS)[home].max(1) as f32;
        for (k, n) in self.list.needs.iter().enumerate().filter(|n| !n.1.goods.is_empty()) {
            let have: f32 = n.goods.iter().map(|g| t.f(self.list.stock(*g))[home]).sum();
            let day = n.desc.amount * heads;
            if have > day {
                continue;
            }
            let mut best: Option<(f32, usize)> = None;
            for g in &n.goods {
                let has =
                    |h: usize| self.is_open(s, h) && t.f(self.list.stock(*g))[h] - t.f(self.list.held(*g))[h] > 0.5;
                if let Some(h) = self.closest(s, from, &self.shops[*g], has) {
                    // Der Weg zählt ein wenig mit
                    let price = self.books.prices[*g] * (1.0 + self.far(s, from, h) / 2000.0);
                    if best.is_none_or(|b| (price, h) < b) {
                        best = Some((price, h));
                    }
                }
            }
            if let Some((_, h)) = best {
                return Some((k, h));
            }
        }
        None
    }
    /// Für alle im Haus einkaufen, was dieser Laden hat und man bezahlen kann
    fn shop(&mut self, s: &mut Stage, r: usize, shop: usize) {
        let Some(home) = self.house(s, PEOPLE, r, HOME) else { return };
        s.tables[HOUSES].u_mut(SHOPPER)[home] = self.now.tick;
        let heads = s.tables[HOUSES].u(RESIDENTS)[home].max(1) as f32;
        let sells = self.works(s, shop).sells.clone();
        for k in 0..self.list.needs.len() {
            let n = &self.list.needs[k];
            let have: f32 = n.goods.iter().map(|g| s.tables[HOUSES].f(self.list.stock(*g))[home]).sum();
            let mut want = (n.desc.amount * heads * STOCKED - have).max(0.0);
            let mut goods: Vec<usize> = n.goods.iter().copied().filter(|g| sells.contains(g)).collect();
            goods.sort_by(|a, b| self.books.prices[*a].total_cmp(&self.books.prices[*b]));
            for g in goods {
                let t = &s.tables[HOUSES];
                let there = (t.f(self.list.stock(g))[shop] - t.f(self.list.held(g))[shop]).max(0.0);
                let price = self.books.prices[g];
                // Nicht alles ausgeben: Es gibt noch andere Dinge
                let purse = self.purse(s, home) * 0.8;
                let get = want.min(there).min(purse / price);
                if get <= 0.0 {
                    continue;
                }
                let paid = self.collect(s, home, get * price);
                let t = &mut s.tables[HOUSES];
                t.f_mut(CASH)[shop] += paid;
                t.f_mut(self.list.stock(g))[shop] -= get;
                t.f_mut(self.list.stock(g))[home] += get;
                want -= get;
            }
        }
    }
    /// Geld aller Bewohner
    pub(crate) fn purse(&self, s: &Stage, home: usize) -> f32 {
        self.residents[home].iter().map(|r| s.tables[PEOPLE].f(MONEY)[*r as usize].max(0.0)).sum()
    }
    /// So viel von allen zusammen einsammeln, jeder nach dem, was er hat
    pub(crate) fn collect(&self, s: &mut Stage, home: usize, sum: f32) -> f32 {
        let all = self.purse(s, home);
        let share = if all > 0.0 { (sum / all).min(1.0) } else { 0.0 };
        let mut got = 0.0;
        for r in &self.residents[home] {
            let m = &mut s.tables[PEOPLE].f_mut(MONEY)[*r as usize];
            let give = m.max(0.0) * share;
            *m -= give;
            got += give;
        }
        got
    }
    /// Beginnt, was jemand hier tun wollte
    pub(super) fn begin(&mut self, s: &mut Stage, r: usize, h: usize) {
        let t = &s.tables[PEOPLE];
        let (does, why) = (t.u(DOING)[r], t.u(WHY)[r] as usize);
        match does {
            WORKS if t.u(JOB)[r] == s.tables[HOUSES].id(h).0 => {
                s.tables[HOUSES].u_mut(PRESENT)[h] += 1;
                s.tables[PEOPLE].u_mut(CAME)[r] = self.now.tick.max(1);
            }
            SHOPS => self.shop(s, r, h),
            VISITS if why > 0 => {
                let price = self.list.needs[why - 1].desc.price;
                let m = &mut s.tables[PEOPLE].f_mut(MONEY)[r];
                if *m >= price {
                    *m -= price;
                    s.tables[HOUSES].f_mut(CASH)[h] += price;
                    s.tables[PEOPLE].f_mut(NEEDS + why - 1)[r] = 1.0;
                }
            }
            AT_HOME | SLEEPS | ILL => {
                if let Some(home) = self.house(s, PEOPLE, r, HOME) {
                    self.eat(s, r, home);
                }
            }
            _ => {}
        }
    }
    /// Arbeit zu Ende: Lohn für die Stunden
    pub(super) fn pay(&mut self, s: &mut Stage, r: usize) {
        let t = &mut s.tables[PEOPLE];
        let came = std::mem::take(&mut t.u_mut(CAME)[r]);
        if came == 0 {
            return;
        }
        let Some(h) = self.house(s, PEOPLE, r, PLACE) else { return };
        let p = &mut s.tables[HOUSES].u_mut(PRESENT)[h];
        *p = p.saturating_sub(1);
        let hours = (self.now.tick - came) as f32 / self.now.per_hour as f32;
        let wage = self.books.wage * (hours / 10.0).min(1.4);
        let public = self.works(s, h).desc.public;
        let have = if public { self.books.money as f32 } else { s.tables[HOUSES].f(CASH)[h] };
        let paid = wage.min(have.max(0.0));
        if public {
            self.books.town("wages", -paid as f64);
        } else {
            s.tables[HOUSES].f_mut(CASH)[h] -= paid;
        }
        let tax = paid * self.people.tax;
        self.books.town("tax on wages", tax as f64);
        s.tables[PEOPLE].f_mut(MONEY)[r] += paid - tax;
        if paid < wage * 0.5 {
            // Wer nicht bezahlt wird, sucht sich etwas anderes
            self.quit(s, r);
        }
    }
}

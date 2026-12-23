//! Warum tut jemand das? Warum steht ein Betrieb still? In Worten, für Spieler, Agenten und die Befehlszeile.
use super::*;
use crate::table::AGE;

impl Town {
    pub fn explain(&self, s: &Stage, table: usize, row: usize) -> String {
        match table {
            PEOPLE => self.explain_person(s, row),
            HOUSES => self.explain_house(s, row),
            CARTS => self.explain_cart(s, row),
            _ => String::new(),
        }
    }
    fn name_of(&self, s: &Stage, h: Option<usize>) -> String {
        h.map_or("nowhere".into(), |h| format!("{} {}", self.works(s, h).name, h))
    }
    fn explain_person(&self, s: &Stage, r: usize) -> String {
        let t = &s.tables[PEOPLE];
        let place = self.house(s, PEOPLE, r, PLACE);
        let to = self.name_of(s, place);
        let under = t.u(EDGE)[r] != 0;
        let hours = |tick: u32| tick.saturating_sub(self.now.tick) as f32 / self.now.per_hour as f32;
        let why = (t.u(WHY)[r] as usize).checked_sub(1).map(|k| &self.list.needs[k].name);
        let does = match t.u(DOING)[r] {
            WORKS => "to work".into(),
            SLEEPS => "to sleep".into(),
            VISITS => format!("for {}", why.map_or("", |w| w)),
            SHOPS => format!("shopping, because {} runs out at home", why.map_or("", |w| w)),
            ILL => "because of being ill".into(),
            LEARNS => "to learn".into(),
            STROLLS => "to look around".into(),
            FIGHTS => "to put out the fire".into(),
            _ => "to be at home".into(),
        };
        let mut v = vec![format!("{:.0} years old, mood {:.2}, money {:.0}", t.f(AGE)[r], t.f(MOOD)[r], t.f(MONEY)[r])];
        v.push(if under {
            format!("on the way to {to} {does}")
        } else {
            format!("at {to} {does}, for {:.1} more hours", hours(t.u(UNTIL)[r]))
        });
        v.push(match (self.house(s, PEOPLE, r, HOME), self.house(s, PEOPLE, r, JOB)) {
            (None, _) => "has no home: there is no free bed that this person found".into(),
            (Some(h), None) if self.can_work(s, r) => {
                format!(
                    "lives in {}, has no work: {} places are open in the town",
                    self.name_of(s, Some(h)),
                    self.books.open
                )
            }
            (h, None) => format!("lives in {}", self.name_of(s, h)),
            (h, j) => format!("lives in {}, works at {}", self.name_of(s, h), self.name_of(s, j)),
        });
        let low: Vec<String> = self
            .list
            .needs
            .iter()
            .enumerate()
            .filter(|(k, _)| t.f(NEEDS + k)[r] < 0.3)
            .map(|(k, n)| format!("{} {:.2}", n.name, t.f(NEEDS + k)[r]))
            .collect();
        if !low.is_empty() {
            v.push(format!("lacks {}", low.join(", ")));
        }
        if let Some(k) = (t.u(SICK)[r] as usize).checked_sub(1) {
            v.push(format!("has {} for {:.0} more hours", self.list.sick[k].0, hours(t.u(SICK_UNTIL)[r])));
        }
        v.join(". ") + "."
    }
    fn explain_house(&self, s: &Stage, h: usize) -> String {
        let (t, w) = (&s.tables[HOUSES], self.works(s, h));
        let mut v = vec![format!("{} {h}", w.name)];
        if w.desc.homes > 0 {
            v.push(format!("{} of {} beds are taken", t.u(RESIDENTS)[h], w.desc.homes));
        }
        if w.desc.workers > 0 {
            v.push(format!(
                "{} of {} places are filled, {} at work now",
                t.u(STAFF)[h],
                w.desc.workers,
                t.u(PRESENT)[h]
            ));
            if t.u(WANTS)[h] < w.desc.workers {
                v.push(format!("wants only {} because stores are full or money is short", t.u(WANTS)[h]));
            }
        }
        if let Some(k) = (t.u(RECIPE)[h] as usize).checked_sub(1) {
            let r = &self.list.recipes[k];
            v.push(format!(
                "makes {} at {:.0} % of what it could, {:.1} money per hour",
                r.name,
                t.f(BUSY)[h] * 100.0,
                self.margin(k) / r.hours
            ));
            for (g, n) in &r.from {
                if t.f(self.list.stock(*g))[h] < n * 0.2 {
                    let (name, all) = (&self.list.goods[*g], self.books.stock[*g]);
                    v.push(format!("waits for {name}: {}, {all:.0} in the whole town", self.short_of(s, h, *g)));
                }
            }
            if r.makes.iter().any(|(g, _)| t.f(self.list.stock(*g))[h] > w.store[*g] * 0.98) {
                v.push("its store is full, nobody fetches the goods".into());
            }
        }
        for g in &w.keeps {
            let (have, name) = (t.f(self.list.stock(*g))[h], &self.list.goods[*g]);
            v.push(format!("keeps {have:.0} of {:.0} {name}", w.store[*g]));
        }
        for g in w.sells.iter().filter(|g| w.buys.contains(g) && t.f(self.list.stock(**g))[h] < 1.0) {
            v.push(format!("has no {} to sell: {}", self.list.goods[*g], self.short_of(s, h, *g)));
        }
        if !w.desc.public && w.desc.workers > 0 {
            let short = if t.u(BROKE)[h] > 0 { ", too little for the wages" } else { "" };
            v.push(format!("cash {:.0}{short}", t.f(CASH)[h]));
        }
        if t.f(SERVED)[h] < 0.99 {
            v.push(format!("gets only {:.0} % of the supplies it needs", t.f(SERVED)[h] * 100.0));
        }
        if t.u(SEG)[h] == 0 && !w.desc.far {
            v.push("has no street".into());
        }
        if t.f(BURNING)[h] > 0.0 {
            v.push(format!("burns, {:.0} % destroyed", t.f(DAMAGE)[h] * 100.0));
        }
        v.join(". ") + "."
    }
    fn explain_cart(&self, s: &Stage, c: usize) -> String {
        let t = &s.tables[CARTS];
        let of = |col| self.name_of(s, self.house(s, CARTS, c, col));
        let good = (t.u(GOOD)[c] as usize).checked_sub(1).map_or("", |g| &self.list.goods[g]);
        let n = t.f(AMOUNT)[c];
        match t.u(TASK)[c] {
            FETCH => format!("drives to {} to fetch {n:.0} {good} for {}", of(SELLER), of(BUYER)),
            LOAD => format!("loads {n:.0} {good} at {}", of(SELLER)),
            BRING => format!("brings {n:.0} {good} from {} to {}", of(SELLER), of(BUYER)),
            UNLOAD => format!("unloads {n:.0} {good} at {}", of(BUYER)),
            BACK => format!("drives home to {}", of(OWNER)),
            _ => format!("waits at {} for an order", of(OWNER)),
        }
    }
}

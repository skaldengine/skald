use super::{home::MARGIN, *};

pub(super) const SPARE: f32 = 0.35;
const DEAR: f32 = 1.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Short {
    Coming(f32),
    Alone,
    Money,
    Spare,
    Carts,
    Soon,
}
impl std::fmt::Display for Short {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::Coming(n) => return write!(f, "{n:.0} are on the way"),
            Self::Alone => "no other building makes, keeps or imports it",
            Self::Money => "there is no money to buy it",
            Self::Spare => "nobody has any to spare",
            Self::Carts => "every cart is busy",
            Self::Soon => "it is ordered within the hour",
        })
    }
}
impl Town {
    pub(super) fn keeps(&self, s: &Stage, h: usize, g: usize) -> bool {
        self.works(s, h).keeps.contains(&g)
    }
    pub(super) fn asks(&self, s: &Stage, from: usize, g: usize) -> f32 {
        let less = if self.keeps(s, from, g) { MARGIN / 3.0 } else { MARGIN };
        self.books.prices[g] * (1.0 - less)
    }
    pub(super) fn stock_in(&mut self, s: &mut Stage, h: usize, w: &Works) {
        for g in w.keeps.iter().copied() {
            let price = self.books.prices[g] * (1.0 - MARGIN);
            if self.books.prices[g] > self.list.base[g] * DEAR {
                continue;
            }
            for _ in 0..w.carts {
                let t = &s.tables[HOUSES];
                let room = w.store[g] - t.f(self.list.stock(g))[h] - t.f(self.list.coming(g))[h];
                let load = self.holds();
                if room < (load * 0.5).min(w.store[g] * 0.3) {
                    break;
                }
                let owed = self.owed(s, h, w);
                if w.desc.public {
                    self.advance(s, h, owed + room.min(load) * price);
                }
                let n = room.min(load).min((s.tables[HOUSES].f(CASH)[h] - owed).max(0.0) / price);
                if n <= 0.5 || !self.send_for(s, h, g, n) {
                    break;
                }
            }
        }
    }
    fn owed(&self, s: &Stage, h: usize, w: &Works) -> f32 {
        let coming = |g: &usize| s.tables[HOUSES].f(self.list.coming(*g))[h] * self.books.prices[*g];
        w.keeps.iter().map(coming).sum()
    }
    fn advance(&mut self, s: &mut Stage, h: usize, sum: f32) {
        let cash = &mut s.tables[HOUSES].f_mut(CASH)[h];
        let can = (self.books.money - self.books.reserve as f64).max(0.0) as f32;
        let put = (sum - *cash).clamp(0.0, can);
        if put > 0.0 {
            *cash += put;
            self.books.town("storehouses", -put as f64);
        }
    }
    pub(super) fn hand_over(&mut self, s: &mut Stage, h: usize, w: &Works) {
        if w.keeps.is_empty() {
            return;
        }
        let spare = (s.tables[HOUSES].f(CASH)[h] - self.owed(s, h, w)).max(0.0);
        s.tables[HOUSES].f_mut(CASH)[h] -= spare;
        self.books.town("storehouses", spare as f64);
    }
    pub(super) fn short_of(&self, s: &Stage, h: usize, g: usize) -> Short {
        let t = &s.tables[HOUSES];
        let coming = t.f(self.list.coming(g))[h];
        let left = |o: &u32| {
            let o = *o as usize;
            t.is_live(o) && o != h && t.f(self.list.stock(g))[o] - t.f(self.list.held(g))[o] > 0.5
        };
        let idle = |o: usize| self.carts[o].iter().any(|c| s.tables[CARTS].u(TASK)[*c as usize] == IDLE);
        let all = &self.makers[g].rows;
        if coming > 0.5 {
            Short::Coming(coming)
        } else if all.iter().all(|o| *o as usize == h) {
            Short::Alone
        } else if t.f(CASH)[h] < self.books.prices[g] {
            Short::Money
        } else if !all.iter().any(left) {
            Short::Spare
        } else if !idle(h) && !all.iter().filter(|o| left(o)).any(|o| idle(*o as usize)) {
            Short::Carts
        } else {
            Short::Soon
        }
    }
}

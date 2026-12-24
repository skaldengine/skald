//! Einmal am Tag je Mensch: älter werden, Laune, Kinder, umziehen, fortgehen, sterben. Dazu, wer neu in die Stadt
//! kommt.
use super::*;
use crate::table::AGE;

impl Town {
    /// Jeder hat seine eigene Zeit am Tag, damit sich die Arbeit verteilt
    pub(super) fn birthday(&mut self, s: &mut Stage, r: usize) {
        let dice = self.dice(s, 0xA6E);
        let row = r as u32;
        let (lives, leave, births) = (self.people.lives, self.people.leave, self.people.births);
        let year = self.now.year.max(0.1);
        s.tables[PEOPLE].f_mut(AGE)[r] += 1.0 / year;
        let age = s.tables[PEOPLE].f(AGE)[r];
        if self.famished(s, r, dice.then(1).f(row)) {
            // Erst die Ursache, dann wie bei jedem anderen der Tod
            self.tell(s, "starved", PEOPLE, r);
            return self.die(s, r, "died");
        }
        if dice.f(row) < (0.0006 + 0.09 * crate::exact::exp((age - lives) / 7.0)) / year {
            return self.die(s, r, "died");
        }
        self.feel(s, r, age);
        self.support(s, r, age);
        if self.can_work(s, r) {
            // Wer schon etwas hat, schaut sich selten um
            if self.house(s, PEOPLE, r, JOB).is_none() {
                self.look_for_job(s, r);
            }
        } else if s.tables[PEOPLE].u(JOB)[r] != 0 {
            self.quit(s, r);
        }
        let mood = s.tables[PEOPLE].f(MOOD)[r];
        if age >= 18.0 && mood < 0.35 && dice.then(2).f(row) < leave * (0.35 - mood) * 6.0 {
            return self.leave(s, r, "left");
        }
        let Some(home) = self.house(s, PEOPLE, r, HOME) else {
            return self.find_home(s, r);
        };
        let crowd = self.residents[home].len() as u32 > self.works(s, home).desc.homes;
        let grown = self.residents[home].iter().filter(|o| s.tables[PEOPLE].f(AGE)[**o as usize] >= 18.0).count();
        if age >= 18.0 && (crowd || grown > 2 && age < 30.0) && dice.then(3).f(row) < 0.08 {
            self.find_home(s, r);
        }
        let fed = self
            .list
            .needs
            .iter()
            .enumerate()
            .all(|(k, n)| n.goods.is_empty() || s.tables[PEOPLE].f(NEEDS + k)[r] > 0.1);
        let room = self.free_beds(s, home) > 0;
        if (18.0..43.0).contains(&age) && grown >= 2 && room && fed && dice.then(4).f(row) < births * 0.5 / year {
            if let Some(c) = self.newborn(s, 0.0, dice.then(5).bits(row)) {
                self.move_in(s, c, home);
                s.tables[PEOPLE].u_mut(PLACE)[c] = s.tables[HOUSES].id(home).0;
                self.enter(s, c, home);
                self.ring(s, PEOPLE, c, self.now.tick + 1 + dice.bits(row) % self.now.per_hour);
                self.books.born += 1;
                self.tell(s, "born", PEOPLE, c);
            }
        }
    }
    fn famished(&mut self, s: &mut Stage, r: usize, luck: f32) -> bool {
        let t = &mut s.tables[PEOPLE];
        let mut limit = f32::MAX;
        for (k, n) in self.list.needs.iter().enumerate().filter(|n| n.1.desc.deadly > 0.0) {
            if t.f(NEEDS + k)[r] <= 0.0 {
                limit = limit.min(n.desc.deadly);
            }
        }
        let days = &mut t.f_mut(STARVED)[r];
        *days = if limit < f32::MAX { *days + 1.0 } else { 0.0 };
        let dead = *days > limit && luck < 0.4;
        self.books.starved += dead as u32;
        dead
    }
    /// Laune: was fehlt, wo man wohnt, ob man Arbeit hat
    fn feel(&mut self, s: &mut Stage, r: usize, age: f32) {
        let t = &s.tables[PEOPLE];
        let (mut sum, mut all) = (0.0, 0.0);
        for (k, n) in self.list.needs.iter().enumerate().filter(|n| age >= n.1.desc.from && age < n.1.desc.until) {
            sum += n.desc.weight * (t.f(NEEDS + k)[r] * 1.6).min(1.0);
            all += n.desc.weight;
        }
        let mut m = if all > 0.0 { sum / all } else { 0.7 };
        match self.house(s, PEOPLE, r, HOME) {
            Some(h) => {
                let t = &s.tables[HOUSES];
                m += t.f(VALUE)[h].clamp(-0.4, 0.2) - (1.0 - t.f(SERVED)[h]) * 0.25;
            }
            None => m -= 0.5,
        }
        if self.can_work(s, r) && t.u(JOB)[r] == 0 {
            m -= 0.25;
        }
        if t.u(SICK)[r] > 0 {
            m -= 0.2;
        }
        let v = &mut s.tables[PEOPLE].f_mut(MOOD)[r];
        *v += (m.clamp(0.0, 1.0) - *v) * 0.25;
    }
    /// Wer nichts verdient, bekommt ein wenig von der Stadt
    fn support(&mut self, s: &mut Stage, r: usize, age: f32) {
        let t = &s.tables[PEOPLE];
        // Genug fürs Nötigste, auch wenn es gerade teuer ist
        let bread: f32 = self
            .list
            .needs
            .iter()
            .filter(|n| n.desc.deadly > 0.0 && !n.goods.is_empty())
            .map(|n| {
                let cheap = n.goods.iter().map(|g| self.books.prices[*g]).fold(f32::MAX, f32::min);
                cheap * n.desc.amount * 1.3
            })
            .sum();
        if age < 16.0 || t.u(JOB)[r] != 0 || self.people.help <= 0.0 {
            return;
        }
        // Ist die Kasse knapp, gibt es nur das Nötigste, und nur für die, die nichts mehr haben
        let rich = self.books.money > self.books.reserve as f64;
        let (help, days) = if rich { ((self.people.help * self.books.wage).max(bread), 6.0) } else { (bread, 2.0) };
        if t.f(MONEY)[r] < help * days && self.books.money > help as f64 {
            self.books.town("help", -help as f64);
            s.tables[PEOPLE].f_mut(MONEY)[r] += help;
        }
    }
    /// Ein Mensch ohne Haus und ohne Geld
    pub(crate) fn newborn(&mut self, s: &mut Stage, age: f32, luck: u32) -> Option<usize> {
        let id = s.tables[PEOPLE].spawn()?;
        let t = &mut s.tables[PEOPLE];
        (t.f_mut(AGE)[id.row()], t.u_mut(LUCK)[id.row()]) = (age, luck);
        let seed = crate::chance::Dice::new(s.seed, luck, 5);
        for k in 0..self.list.needs.len() {
            s.tables[PEOPLE].f_mut(NEEDS + k)[id.row()] = seed.range(k as u32, 0.45, 1.0);
        }
        s.first_values(PEOPLE, &[id.row() as u32], &[]);
        Some(id.row())
    }
    pub(super) fn find_home(&mut self, s: &mut Stage, r: usize) {
        let n = self.all.rows.len();
        let dice = self.dice(s, 0x803);
        let mut best: Option<(f32, usize)> = None;
        for k in 0..24.min(n as u32) {
            let h = self.all.rows[dice.then(k).pick(r as u32, n)] as usize;
            if !s.tables[HOUSES].is_live(h) || self.free_beds(s, h) == 0 {
                continue;
            }
            let good = s.tables[HOUSES].f(VALUE)[h] + self.free_beds(s, h) as f32 * 0.02;
            if best.is_none_or(|b| good > b.0) {
                best = Some((good, h));
            }
        }
        let Some((_, h)) = best else { return };
        let homeless = self.house(s, PEOPLE, r, HOME).is_none();
        self.move_in(s, r, h);
        if homeless && self.here(s, r).is_none_or(|x| x == h) && s.tables[PEOPLE].u(EDGE)[r] == 0 {
            s.tables[PEOPLE].u_mut(PLACE)[r] = s.tables[HOUSES].id(h).0;
            self.enter(s, r, h);
            self.ring(s, PEOPLE, r, self.now.tick + 1);
        }
    }
    pub(crate) fn die(&mut self, s: &mut Stage, r: usize, how: &str) {
        self.books.died += 1;
        // Das Geld erbt, wer noch im Haus wohnt, sonst die Stadt
        let money = std::mem::take(&mut s.tables[PEOPLE].f_mut(MONEY)[r]);
        let heirs = self.house(s, PEOPLE, r, HOME).map(|h| self.residents[h].clone()).unwrap_or_default();
        match heirs.iter().find(|o| **o as usize != r) {
            Some(o) => s.tables[PEOPLE].f_mut(MONEY)[*o as usize] += money,
            None => self.books.town("inherited", money as f64),
        }
        self.gone(s, r, how);
    }
    pub(crate) fn leave(&mut self, s: &mut Stage, r: usize, how: &str) {
        self.books.left += 1;
        self.books.flow("moved", -s.tables[PEOPLE].f(MONEY)[r]);
        self.gone(s, r, how);
    }
    fn gone(&mut self, s: &mut Stage, r: usize, how: &str) {
        self.tell(s, how, PEOPLE, r);
        self.quit(s, r);
        self.step_out(s, r);
        self.move_out(s, r);
        s.tables[PEOPLE].remove(r);
    }
    /// Wer von draußen kommt: Solange Betten frei sind und es sich herumspricht, dass es hier gut ist
    pub(super) fn arrivals(&mut self, s: &mut Stage) {
        let t = &s.tables[HOUSES];
        let beds: Vec<u32> = t.each().filter(|h| self.free_beds(s, *h) > 0).map(|h| h as u32).collect();
        self.books.beds = beds.iter().map(|h| self.free_beds(s, *h as usize)).sum();
        let count = s.tables[PEOPLE].count() as f32;
        let work = (self.books.open as f32 / count.max(20.0) * 20.0).min(1.0);
        let dice = self.dice(s, 0xA77);
        let want =
            self.people.arrive * count.max(20.0) / 24.0 * (self.books.mood * 1.6).min(1.0) * (0.15 + 0.85 * work);
        let n = ((want + dice.f(0)) as u32).min(self.books.beds);
        for k in 0..n {
            let h = beds[dice.then(1).pick(k, beds.len())] as usize;
            if self.free_beds(s, h) > 0 {
                self.settle(s, h, dice.then(2).then(k), true);
            }
        }
    }
    /// Jemand Neues zieht in dieses Haus: allein, als Paar oder mit Kindern
    pub(crate) fn settle(&mut self, s: &mut Stage, h: usize, dice: Dice, walks: bool) -> u32 {
        let old = dice.range(0, 20.0, 34.0) + dice.f(1) * dice.f(2) * 40.0;
        let mut ages = vec![old];
        if dice.f(3) < 0.75 {
            ages.push((old + dice.range(4, -4.0, 4.0)).max(18.0));
            let kids = if (24.0..52.0).contains(&old) { dice.pick(5, 4) } else { 0 };
            ages.extend((0..kids).map(|k| dice.range(6 + k as u32, 0.0, (old - 20.0).clamp(1.0, 15.0))));
        }
        // Einmal für alle gesucht: Es gibt viele Häuser und höchstens ein paar Tore
        let gate = || self.all.rows.iter().map(|g| *g as usize).find(|g| self.works(s, *g).gate);
        let gate = if walks { gate() } else { None };
        let mut n = 0;
        for (k, age) in ages.into_iter().take(self.free_beds(s, h) as usize).enumerate() {
            let k = k as u32;
            let Some(r) = self.newborn(s, age, dice.then(20).bits(k)) else { break };
            if age >= 18.0 {
                s.tables[PEOPLE].f_mut(MONEY)[r] = self.people.purse;
                self.books.flow("moved", self.people.purse);
            }
            self.move_in(s, r, h);
            self.books.came += 1;
            n += 1;
            match gate {
                Some(g) => {
                    let stay = self.now.tick + self.now.per_hour;
                    s.tables[PEOPLE].u_mut(STAY)[r] = stay;
                    self.set_out(s, PEOPLE, r, g, h);
                }
                None => {
                    s.tables[PEOPLE].u_mut(PLACE)[r] = s.tables[HOUSES].id(h).0;
                    self.enter(s, r, h);
                    self.ring(s, PEOPLE, r, self.now.tick + 1 + dice.then(30).bits(k) % self.now.per_hour);
                }
            }
            let at = self.at(s, HOUSES, gate.unwrap_or(h));
            (s.tables[PEOPLE].f_mut(X)[r], s.tables[PEOPLE].f_mut(Z)[r]) = (at.x, at.y);
            if walks && k == 0 {
                self.tell(s, "arrived", PEOPLE, r);
            }
        }
        n
    }
}

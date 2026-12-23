//! Feuer: bricht aus, wächst, springt über, wird gelöscht oder frisst das Haus.
use super::*;

/// Alle so viele Schritte
const PAUSE: u32 = 4;

impl Town {
    pub(super) fn burn(&mut self, s: &mut Stage) {
        let Some(d) = self.desc.fire.clone().filter(|_| self.now.tick % PAUSE == 0) else { return };
        let dice = self.dice(s, 0xF14E);
        let dt = PAUSE as f32 / self.now.per_hour as f32;
        // Irgendwo fängt es von allein an
        let n = self.all.rows.len();
        if n > 0 && dice.f(0) < d.per_year / (self.now.year * 24.0) * dt {
            let h = self.all.rows[dice.pick(1, n)] as usize;
            if s.tables[HOUSES].is_live(h) && dice.f(2) < self.works(s, h).desc.burns {
                self.ignite(s, h);
            }
        }
        for h in self.burning.clone() {
            let h = h as usize;
            if !s.tables[HOUSES].is_live(h) || s.tables[HOUSES].f(BURNING)[h] <= 0.0 {
                self.burning.retain(|b| *b as usize != h);
                continue;
            }
            let fights = |r: &&u32| s.tables[PEOPLE].u(DOING)[**r as usize] == FIGHTS;
            let hands = self.inside[h].iter().filter(fights).count() as f32;
            let row = h as u32;
            if hands < 2.0 && dice.then(4).f(row) < 0.3 {
                self.alarm(s, h);
            }
            let easy = self.works(s, h).desc.burns.max(0.2);
            let t = &mut s.tables[HOUSES];
            let f = &mut t.f_mut(BURNING)[h];
            *f = (*f + (0.9 * easy - hands * 0.7) * dt).min(1.0);
            let f = *f;
            if f <= 0.0 {
                t.f_mut(BURNING)[h] = 0.0;
                self.tell(s, "saved", HOUSES, h);
                continue;
            }
            let hurt = &mut t.f_mut(DAMAGE)[h];
            *hurt += f * 0.35 * dt;
            if *hurt >= 1.0 {
                self.tell(s, "burnt", HOUSES, h);
                self.take_down(s, h);
                continue;
            }
            // Zu den Nachbarn, eher mit dem Wind
            let p = self.at(s, HOUSES, h);
            let mut near = vec![];
            self.all.spots.each(p, 22.0, |o, q, d2| {
                if o as usize != h {
                    near.push((o, q - p, d2.sqrt()));
                }
            });
            for (o, way, far) in near {
                let o_ = o as usize;
                if !s.tables[HOUSES].is_live(o_) || s.tables[HOUSES].f(BURNING)[o_] > 0.0 {
                    continue;
                }
                let wind = 1.0 + way.normalize_or_zero().dot(self.wind).clamp(-0.8, 1.5);
                let odds = f * f * d.spread * self.works(s, o_).desc.burns * wind * (1.0 - far / 24.0) * 0.5 * dt;
                if dice.then(9 + o).f(row) < odds {
                    self.ignite(s, o_);
                }
            }
        }
    }
    pub fn ignite(&mut self, s: &mut Stage, h: usize) {
        if s.tables[HOUSES].f(BURNING)[h] > 0.0 {
            return;
        }
        s.tables[HOUSES].f_mut(BURNING)[h] = 0.05;
        put_in(&mut self.burning, h);
        self.tell(s, "fire", HOUSES, h);
        // Wer drin ist und nicht löscht, läuft hinaus
        for r in self.inside[h].clone() {
            let home = self.house(s, PEOPLE, r as usize, HOME).filter(|x| *x != h);
            if let Some(to) = home {
                self.pay(s, r as usize);
                self.go(s, r as usize, h, to, AT_HOME, 0, 1.0);
            }
        }
        self.alarm(s, h);
    }
    /// Die nächste Wache schickt, wer gerade da ist
    fn alarm(&mut self, s: &mut Stage, h: usize) {
        let Some(tag) = self.list.fire else { return };
        let staffed = |o: usize| o != h && s.tables[HOUSES].u(PRESENT)[o] > 0;
        let Some(from) = self.closest(s, h, &self.tagged[tag], staffed) else { return };
        let ready = |r: &&u32| s.tables[PEOPLE].u(CAME)[**r as usize] > 0;
        let who: Vec<u32> = self.inside[from].iter().filter(ready).take(6).copied().collect();
        for r in who {
            self.pay(s, r as usize);
            self.go(s, r as usize, from, h, FIGHTS, 0, 3.0);
        }
    }
    pub fn fires(&self) -> &[u32] {
        &self.burning
    }
    pub(crate) fn find_fires(&mut self, s: &Stage) {
        let t = &s.tables[HOUSES];
        self.burning = t.each().filter(|h| t.f(BURNING)[*h] > 0.0).map(|h| h as u32).collect();
    }
}

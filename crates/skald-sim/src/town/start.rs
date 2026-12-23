//! Der erste Morgen: Straßen, Zonen, Häuser, Menschen und volle Lager.
use super::*;
use crate::roads::Curve;
use anyhow::Context;

impl Town {
    pub fn start(&mut self, s: &mut Stage) -> Result<()> {
        let d = self.desc.start.clone();
        for (i, r) in d.road.iter().enumerate() {
            let kind = self.roads.names.iter().position(|n| *n == r.kind).unwrap_or(0);
            let p: Vec<Vec2> = r.points.iter().map(|p| Vec2::from(*p)).collect();
            let done = self.roads.add(kind as u32, &Curve::through(&p));
            done.with_context(|| format!("[[start.road]] number {}", i + 1))?;
        }
        self.fresh(s);
        for z in &d.zone {
            let kind = self.list.zones.iter().position(|n| n.0 == z.kind);
            let area: Vec<Vec2> = z.area.iter().map(|p| Vec2::from(*p)).collect();
            self.mark(s, kind, &area);
        }
        for (i, b) in d.building.iter().enumerate() {
            let kind = self.list.works.iter().position(|w| w.name == b.kind).unwrap_or(0);
            let mut f = match b.yaw {
                Some(yaw) => self.placed(s, kind, b.pos.into(), yaw),
                None => self.fits(s, kind, b.pos.into(), 0.0),
            };
            if f.why.starts_with("costs") || f.why.starts_with("needs ") && self.list.works[kind].on.is_none() {
                f.why.clear();
            }
            anyhow::ensure!(f.ok(), "[[start.building]] number {}, '{}': {}", i + 1, b.kind, f.why);
            self.put_up(s, &f);
        }
        self.fresh(s);
        let people = self.people.start as f32;
        if let Some(t) = &d.town {
            self.fill(s, people * t.fill);
        }
        self.undo = Default::default();
        self.stock_up(s);
        self.move_all_in(s);
        self.feed(s);
        Ok(())
    }
    /// Lager am ersten Tag: genug, bis alles läuft
    fn stock_up(&mut self, s: &mut Stage) {
        for h in s.tables[HOUSES].each().collect::<Vec<_>>() {
            let w = self.works(s, h).clone();
            let mut give = |g: usize, n: f32| {
                s.tables[HOUSES].f_mut(self.list.stock(g))[h] += n;
                self.books.made[g] += n as f64;
            };
            w.buys.iter().for_each(|g| give(*g, w.desc.store * 0.6));
            w.makes.iter().for_each(|g| give(*g, w.desc.store * 0.5));
            if w.desc.homes > 0 {
                for n in self.list.needs.iter().filter(|n| !n.goods.is_empty()) {
                    give(n.goods[0], n.desc.amount * w.desc.homes as f32 * 2.0);
                }
            }
        }
    }
    fn move_all_in(&mut self, s: &mut Stage) {
        self.books.wage = self.people.wage;
        let want = self.people.start as usize;
        let dice = self.dice(s, 0x57A7);
        for round in 0..6u32 {
            for h in self.all.rows.clone() {
                if s.tables[PEOPLE].count() >= want {
                    break;
                }
                // Ein paar Betten bleiben am Anfang frei
                if self.free_beds(s, h as usize) > 0 && dice.then(round).f(h) < 0.85 {
                    self.settle(s, h as usize, dice.then(round + 100).then(h), false);
                }
            }
        }
        self.count_vacant(s);
        let all: Vec<usize> = s.tables[PEOPLE].each().collect();
        let work = all.into_iter().filter(|r| self.can_work(s, *r));
        for (k, r) in work.collect::<Vec<_>>().into_iter().enumerate() {
            if k % 200 == 0 {
                self.count_vacant(s);
            }
            self.look_for_job(s, r);
        }
        self.events.clear();
    }
}

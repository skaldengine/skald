//! Zonen wachsen von selbst: Was der Stadt fehlt, entsteht dort, wo es erlaubt ist, Haus an Haus entlang der Straßen.
use super::*;

/// Stunden, die ein Betrieb am Tag arbeitet
pub(super) const HOURS: f32 = 8.0;

impl Town {
    /// Wie viele Häuser jeder Art noch nützlich wären, wenn hier so viele Menschen leben
    pub fn shortage(&self, s: &Stage, people: f32) -> Vec<f32> {
        let l = &self.list;
        let t = &s.tables[HOUSES];
        let mut count = vec![0.0f32; l.works.len()];
        t.each().for_each(|h| count[t.u(KIND)[h] as usize] += 1.0);
        // Was die Menschen brauchen, und was dafür gebraucht wird
        let mut eaten = vec![0.0f32; l.goods.len()];
        for n in l.needs.iter().filter(|n| !n.goods.is_empty()) {
            let years = (n.desc.until.min(80.0) - n.desc.from).max(0.0) / 80.0;
            n.goods.iter().for_each(|g| eaten[*g] += people * n.desc.amount * years / n.goods.len() as f32);
        }
        let can: Vec<usize> = l.works.iter().flat_map(|w| w.recipes.iter().copied()).collect();
        let gives = |r: usize, g: usize| can_do(&can, r) && l.recipes[r].makes.iter().any(|m| m.0 == g);
        let mut need = eaten.clone();
        for _ in 0..8 {
            let mut next = eaten.clone();
            for g in 0..need.len() {
                let all: Vec<usize> = (0..l.recipes.len()).filter(|r| gives(*r, g)).collect();
                for r in &all {
                    let made = l.recipes[*r].makes.iter().find(|m| m.0 == g).map_or(1.0, |m| m.1);
                    l.recipes[*r]
                        .from
                        .iter()
                        .for_each(|(f, n)| next[*f] += need[g] / all.len() as f32 * n / made.max(1e-6));
                }
            }
            need = next;
        }
        // Was ein Haus davon schafft, an jeder Ware gleich lang
        let makes = |w: &Works, g: usize| -> f32 {
            let one = |r: &usize| {
                l.recipes[*r].makes.iter().filter(|m| m.0 == g).map(|m| m.1 / l.recipes[*r].hours).sum::<f32>()
            };
            w.recipes.iter().map(one).sum::<f32>() * HOURS / w.recipes.len().max(1) as f32
        };
        let have: Vec<f32> =
            (0..need.len()).map(|g| l.works.iter().zip(&count).map(|(w, n)| makes(w, g) * n).sum()).collect();
        let sold: Vec<f32> = (0..need.len())
            .map(|g| l.works.iter().zip(&count).filter(|w| w.0.sells.contains(&g)).map(|w| w.0.store[g] * w.1).sum())
            .collect();
        let beds: f32 = l.works.iter().zip(&count).map(|(w, n)| w.desc.homes as f32 * n).sum();
        let missing = |w: &Works| -> f32 {
            let mut m = 0.0f32;
            for g in &w.makes {
                m = m.max((need[*g] * 1.15 - have[*g]) / makes(w, *g).max(1e-6));
            }
            for g in w.sells.iter().filter(|g| !w.makes.contains(g)) {
                m = m.max((eaten[*g] * 1.6 - sold[*g]) / w.store[*g].max(1.0));
            }
            // Betten sind nur für Wohnhäuser ein Grund: Niemand baut eine Backstube, um dort zu schlafen
            m.max(self.service(w, &count, people)).max(if w.desc.homes > 0 && w.desc.workers == 0 {
                (people - beds) / w.desc.homes as f32
            } else {
                0.0
            })
        };
        l.works.iter().map(|w| missing(w)).collect()
    }
    /// Häuser, die man besucht: Wirtshaus, Schule, Heiler, Wache
    fn service(&self, w: &Works, count: &[f32], people: f32) -> f32 {
        let l = &self.list;
        let room = |w: &Works| w.desc.room as f32;
        let have = |tag: usize| -> f32 {
            l.works.iter().zip(count).filter(|o| o.0.is_a(&l.tags[tag])).map(|(o, n)| room(o) * n).sum()
        };
        let mine = |tag: Option<usize>| tag.filter(|t| w.is_a(&l.tags[*t]));
        let mut m = 0.0f32;
        for n in &l.needs {
            if let Some(tag) = mine(n.at) {
                // Alle zugleich am Abend: ein Viertel des Tages
                let seats = people / n.desc.lasts.max(0.1) * n.desc.hours / 6.0 * 0.5;
                m = m.max((seats - have(tag)) / room(w));
            }
        }
        for (p, tag) in &l.plans {
            if let Some(tag) = mine(*tag) {
                m = m.max((people * p.share * (p.age[1] + 1.0 - p.age[0]) / 80.0 - have(tag)) / room(w));
            }
        }
        for tag in l.sick.iter().map(|s| s.2).chain([l.fire]) {
            if let Some(tag) = mine(tag) {
                m = m.max((people * 0.012 - have(tag)) / room(w));
            }
        }
        m
    }
    /// Jede Stunde: ein paar neue Häuser, wenn sie gebraucht werden
    pub(super) fn grow(&mut self, s: &mut Stage) {
        if self.list.zones.is_empty() || self.zones.iter().all(|z| *z == 0) || self.roads.is_empty() {
            return;
        }
        let people = s.tables[PEOPLE].count() as f32;
        // Ein paar Betten mehr, als gerade gebraucht werden, solange es den Leuten hier gefällt
        let room = if self.books.mood > 0.45 { (people * 0.03).max(6.0) } else { 0.0 };
        let mut miss = self.shortage(s, people + room);
        self.employ(&mut miss, people);
        for _ in 0..1 + (people / 3000.0) as usize {
            // Ging jetzt keines, geht in diesem Schritt auch kein weiteres: Es wären dieselben Stellen
            if !self.sprout(s, &miss) {
                break;
            }
        }
    }
    /// Viele ohne Arbeit: Jemand macht etwas auf, das seine Löhne einbringt
    fn employ(&self, miss: &mut [f32], people: f32) {
        let spare = self.books.idle as f32 - self.books.open as f32 - people * 0.04;
        if spare <= 0.0 {
            return;
        }
        if let Some((_, k)) = self.best_business().filter(|b| b.0 > self.books.wage * 1.3) {
            miss[k] = miss[k].max(spare / self.list.works[k].desc.workers as f32);
        }
    }
    /// Welche Hausart am Tag das meiste je Arbeitendem einbringt, und wie viel
    pub(super) fn best_business(&self) -> Option<(f32, usize)> {
        let gain = |w: &Works| {
            let best = w.recipes.iter().map(|r| self.margin(*r) / self.list.recipes[*r].hours).fold(0.0, f32::max);
            best * HOURS / w.desc.workers.max(1) as f32
        };
        let all = self.list.works.iter().enumerate().filter(|w| w.1.desc.workers > 0 && !w.1.desc.public);
        all.map(|(k, w)| (gain(w), k)).max_by(|a, b| a.0.total_cmp(&b.0))
    }
    fn sprout(&mut self, s: &mut Stage, miss: &[f32]) -> bool {
        let dice = self.dice(s, 0x6A0 + self.fresh_built.len() as u32);
        let live: Vec<u32> = self.roads.live().map(|g| g.0).collect();
        let mut kinds: Vec<usize> = (0..miss.len()).filter(|k| miss[*k] > 0.3).collect();
        kinds.sort_by(|a, b| miss[*b].total_cmp(&miss[*a]));
        for k in kinds.into_iter().take(3) {
            for i in 0..24 {
                let e = live[dice.then(i).pick(k as u32, live.len())];
                let side = dice.then(i).bits(99) & 1 == 1;
                if let Some(h) = self.fill_gap(s, e, side, &mut |_, _| Some(k)) {
                    s.tables[HOUSES].u_mut(GROWN)[h] = 1;
                    self.tell(s, "built", HOUSES, h);
                    return true;
                }
            }
        }
        false
    }
    /// Die erste Lücke auf einer Straßenseite, in die etwas passt. `kind` sagt, was in dieser Zone entstehen soll
    fn fill_gap(
        &mut self,
        s: &mut Stage,
        seg: u32,
        right: bool,
        kind: &mut dyn FnMut(usize, &Self) -> Option<usize>,
    ) -> Option<usize> {
        let mut at = 2.0;
        self.next_gap(s, seg, right, &mut at, kind)
    }
    fn next_gap(
        &mut self,
        s: &mut Stage,
        seg: u32,
        right: bool,
        at: &mut f32,
        kind: &mut dyn FnMut(usize, &Self) -> Option<usize>,
    ) -> Option<usize> {
        let len = self.roads.len(seg);
        let wide = self.roads.desc(seg).width * 0.5;
        while *at < len - 2.0 {
            let (p, d) = self.roads.segs[seg as usize].curve.look(*at + 3.0);
            let out = if right { Vec2::new(-d.y, d.x) } else { Vec2::new(d.y, -d.x) };
            let zone = self.zones[s.ground.at(p.x + out.x * (wide + 5.0), p.y + out.y * (wide + 5.0))] as usize;
            let k = zone.checked_sub(1).and_then(|z| {
                let k = kind(z, self)?;
                self.list.zones[z].2.contains(&k).then_some(k)
            });
            let Some(k) = k else {
                *at += 5.0;
                continue;
            };
            let size = self.list.works[k].size();
            let (p, d) = self.roads.segs[seg as usize].curve.look(*at + size.x * 0.5);
            let out = if right { Vec2::new(-d.y, d.x) } else { Vec2::new(d.y, -d.x) };
            let f = self.fits_free(s, k, p + out * (wide + 1.0 + size.y * 0.5));
            if f.ok() && f.spot.is_some_and(|p| p.seg == seg) {
                *at += size.x + 0.05;
                return self.put_up(s, &f);
            }
            *at += 0.75;
        }
        None
    }
    /// Wie [`Town::fits`], aber Geld spielt keine Rolle: Es kommt von denen, die hier bauen wollen
    fn fits_free(&self, s: &Stage, kind: usize, at: Vec2) -> Fit {
        let mut f = self.moved(s, kind, at, 0.0);
        if f.why.starts_with("costs") || f.why.starts_with("needs ") && self.list.works[kind].on.is_none() {
            f.why.clear();
        }
        f
    }
    /// Am Anfang: alle Zonen füllen, bis alle eine Wohnung und das Nötige haben
    pub fn fill(&mut self, s: &mut Stage, people: f32) {
        self.fresh(s);
        let dice = self.dice(s, 0xF177);
        let mut miss = self.shortage(s, people);
        let mut sides: Vec<(u32, bool)> = self.roads.live().flat_map(|g| [(g.0, true), (g.0, false)]).collect();
        // Von innen nach außen, dann ist eine kleine Stadt auch eine
        let mid = self.middle();
        let far = |g: &(u32, bool)| self.roads.segs[g.0 as usize].curve.nearest(mid).1;
        sides.sort_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b)));
        let mut n = 0u32;
        for (seg, right) in sides {
            let mut at = 2.0;
            loop {
                n += 1;
                let mut kind = |zone: usize, t: &Self| {
                    // Je mehr fehlt, desto eher
                    let odds = |k: &usize| miss[*k].max(0.0) / if t.list.works[*k].desc.homes > 0 { 1.0 } else { 0.4 };
                    let all = &t.list.zones[zone].2;
                    let sum: f32 = all.iter().map(odds).sum();
                    let mut x = dice.f(n) * sum;
                    all.iter().copied().find(|k| (x -= odds(k), x < 0.0 && miss[*k] > 0.05).1)
                };
                let Some(h) = self.next_gap(s, seg, right, &mut at, &mut kind) else { break };
                let k = s.tables[HOUSES].u(KIND)[h] as usize;
                // Häuser derselben Art teilen sich, was fehlt
                let (beds, all) = (self.list.works[k].desc.homes as f32, self.list.works.clone());
                miss[k] -= 1.0;
                if beds > 0.0 {
                    let homes = |w: &(usize, &Arc<Works>)| w.0 != k && w.1.desc.homes > 0 && w.1.desc.workers == 0;
                    all.iter().enumerate().filter(homes).for_each(|(o, w)| {
                        miss[o] -= beds / w.desc.homes as f32;
                    });
                }
                s.tables[HOUSES].u_mut(GROWN)[h] = 1;
                if self.fresh_built.len() > 40 {
                    self.fresh(s);
                }
            }
            if miss.iter().all(|m| *m < 0.3) {
                break;
            }
        }
        self.fresh(s);
    }
    fn middle(&self) -> Vec2 {
        let all: Vec<Vec2> = self.roads.nodes.iter().filter(|n| n.out.len() > 2).map(|n| n.at.into()).collect();
        all.iter().sum::<Vec2>() / all.len().max(1) as f32
    }
}
fn can_do(all: &[usize], r: usize) -> bool {
    all.contains(&r)
}

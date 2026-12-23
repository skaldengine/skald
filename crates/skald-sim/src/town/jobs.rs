//! Arbeit finden und verlieren.
use super::*;

impl Town {
    pub(crate) fn quit(&mut self, s: &mut Stage, r: usize) {
        if let Some(h) = self.house(s, PEOPLE, r, JOB) {
            if s.tables[PEOPLE].u(CAME)[r] > 0 {
                s.tables[PEOPLE].u_mut(CAME)[r] = 0;
                let p = &mut s.tables[HOUSES].u_mut(PRESENT)[h];
                *p = p.saturating_sub(1);
            }
            take_out(&mut self.staff[h], r);
            s.tables[HOUSES].u_mut(STAFF)[h] = self.staff[h].len() as u32;
        }
        s.tables[PEOPLE].u_mut(JOB)[r] = 0;
    }
    pub(crate) fn hire(&mut self, s: &mut Stage, r: usize, h: usize) {
        self.quit(s, r);
        s.tables[PEOPLE].u_mut(JOB)[r] = s.tables[HOUSES].id(h).0;
        put_in(&mut self.staff[h], r);
        s.tables[HOUSES].u_mut(STAFF)[h] = self.staff[h].len() as u32;
    }
    /// Gehört jemand zu denen, die arbeiten?
    pub(crate) fn can_work(&self, s: &Stage, r: usize) -> bool {
        let p = &s.tables[PEOPLE];
        self.habits(p.f(crate::table::AGE)[r], p.u(LUCK)[r]).is_some_and(|p| p.0.work.is_some() && p.1.is_none())
    }
    /// Eine Stelle suchen: ein paar offene ansehen, die nächste nehmen
    pub(crate) fn look_for_job(&mut self, s: &mut Stage, r: usize) {
        let Some(home) = self.house(s, PEOPLE, r, HOME) else { return };
        let dice = self.dice(s, 0x70B);
        let mut best: Option<(f32, usize)> = None;
        for k in 0..12.min(self.vacant.len() as u32) {
            let h = self.vacant[dice.then(k).pick(r as u32, self.vacant.len())] as usize;
            let t = &s.tables[HOUSES];
            if !t.is_live(h) || t.u(STAFF)[h] >= t.u(WANTS)[h] {
                continue;
            }
            let way = self.far(s, home, h);
            if best.is_none_or(|b| (way, h) < b) {
                best = Some((way, h));
            }
        }
        if let Some((_, h)) = best {
            self.hire(s, r, h);
        }
    }
    pub(crate) fn vacant(&self) -> &[u32] {
        &self.vacant
    }
    pub(crate) fn set_vacant(&mut self, s: &Stage, v: Vec<u32>) {
        self.vacant = v;
        self.vacant.retain(|h| (*h as usize) < s.tables[HOUSES].rows());
    }
    pub(crate) fn count_vacant(&mut self, s: &Stage) {
        let t = &s.tables[HOUSES];
        self.vacant = t.each().filter(|h| t.u(STAFF)[*h] < t.u(WANTS)[*h]).map(|h| h as u32).collect();
        self.books.open = self.vacant.iter().map(|h| t.u(WANTS)[*h as usize] - t.u(STAFF)[*h as usize]).sum();
    }
    /// Einziehen
    pub(crate) fn move_in(&mut self, s: &mut Stage, r: usize, h: usize) {
        self.move_out(s, r);
        // Wer gerade hier zu Besuch ist, ist keiner mehr
        if self.inside.get(h).is_some_and(|v| v.binary_search(&(r as u32)).is_ok()) {
            let v = &mut s.tables[HOUSES].u_mut(VISITORS)[h];
            *v = v.saturating_sub(1);
        }
        s.tables[PEOPLE].u_mut(HOME)[r] = s.tables[HOUSES].id(h).0;
        put_in(&mut self.residents[h], r);
        s.tables[HOUSES].u_mut(RESIDENTS)[h] = self.residents[h].len() as u32;
    }
    pub(crate) fn move_out(&mut self, s: &mut Stage, r: usize) {
        if let Some(h) = self.house(s, PEOPLE, r, HOME) {
            take_out(&mut self.residents[h], r);
            s.tables[HOUSES].u_mut(RESIDENTS)[h] = self.residents[h].len() as u32;
            if self.inside[h].binary_search(&(r as u32)).is_ok() {
                s.tables[HOUSES].u_mut(VISITORS)[h] += 1;
            }
        }
        s.tables[PEOPLE].u_mut(HOME)[r] = 0;
    }
    pub(crate) fn free_beds(&self, s: &Stage, h: usize) -> u32 {
        self.works(s, h).desc.homes.saturating_sub(s.tables[HOUSES].u(RESIDENTS)[h])
    }
}

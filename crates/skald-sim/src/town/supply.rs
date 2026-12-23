//! Leitungen: Wasser, Strom, Wärme. Wer zusammenhängt, teilt sich, was die Quellen geben.
use super::*;

impl Town {
    pub(crate) fn feed(&mut self, s: &mut Stage) {
        if self.list.supplies.is_empty() {
            return;
        }
        let parts = self.roads.parts();
        let t = &s.tables[HOUSES];
        let mut share = vec![1.0f32; t.rows()];
        for (k, name) in self.list.supplies.iter().enumerate() {
            let d = &self.desc.supply[name];
            let gives = |h: usize| -> f32 {
                let w = self.works(s, h);
                let g: f32 = w.gives.iter().filter(|g| g.0 == k).map(|g| g.1).sum();
                // Eine Quelle mit Arbeitern braucht auch welche
                if w.desc.workers > 0 { g * (t.u(STAFF)[h] as f32 / w.desc.workers as f32).min(1.0) } else { g }
            };
            let uses = |h: usize| -> f32 { self.works(s, h).uses.iter().filter(|g| g.0 == k).map(|g| g.1).sum() };
            let sources: Vec<(usize, f32)> = t.each().map(|h| (h, gives(h))).filter(|g| g.1 > 0.0).collect();
            let users: Vec<(usize, f32)> = t.each().map(|h| (h, uses(h))).filter(|g| g.1 > 0.0).collect();
            if d.along == "reach" {
                // Jede Quelle verteilt sich auf alle in ihrem Umkreis
                let near = |a: usize, b: usize| self.at(s, HOUSES, a).distance(self.at(s, HOUSES, b)) <= d.reach;
                let mut got = vec![0.0f32; users.len()];
                for (h, much) in &sources {
                    let mine: Vec<usize> = (0..users.len()).filter(|u| near(*h, users[*u].0)).collect();
                    let need: f32 = mine.iter().map(|u| users[*u].1).sum();
                    mine.iter().for_each(|u| got[*u] += much / need.max(1e-6));
                }
                users.iter().zip(got).for_each(|((h, _), g)| share[*h] = share[*h].min(g.min(1.0)));
                continue;
            }
            let net = |h: usize| {
                let seg = t.u(SEG)[h].checked_sub(1)?;
                Some(parts[self.roads.segs[seg as usize].ends[0] as usize] as usize)
            };
            let (mut have, mut need) = (vec![0.0f32; parts.len()], vec![0.0f32; parts.len()]);
            sources.iter().filter_map(|(h, g)| Some((net(*h)?, g))).for_each(|(n, g)| have[n] += g);
            users.iter().filter_map(|(h, g)| Some((net(*h)?, g))).for_each(|(n, g)| need[n] += g);
            for (h, _) in &users {
                let got = net(*h).map_or(0.0, |n| (have[n] / need[n].max(1e-6)).min(1.0));
                share[*h] = share[*h].min(got);
            }
        }
        let live: Vec<usize> = t.each().collect();
        let v = s.tables[HOUSES].f_mut(SERVED);
        live.into_iter().for_each(|h| v[h] = share[h].max(0.1));
    }
}

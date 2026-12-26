use super::{SUN, Shadows, lamps::Holder, lists::rougher, look::IMAGES};

impl Shadows {
    pub(super) fn keep_to_the_budget(&mut self, now: u64, live: bool) {
        let mut lamps = vec![(0, 0); self.lamps.all.len()];
        for a in self.lists.answers(now) {
            self.loads[a.slot] = a.load;
            if a.slot >= SUN {
                let lamp = lamps.get_mut((a.slot - SUN) / IMAGES);
                lamp.into_iter().for_each(|all| *all = (all.0 + a.triangles, all.1 + 1));
                continue;
            }
            let most = self.grade.triangles / if a.slot % 2 == 0 { 2 } else { 6 };
            let r = &mut self.rough[a.slot];
            *r = if live { rougher(*r, a.triangles, most) } else { 1.0 };
        }
        for (h, (n, faces)) in self.lamps.all.iter_mut().zip(lamps).filter(|l| l.1.0 > 0) {
            let all = |h: &Holder| n / faces * h.look.count() as u32;
            h.iter_mut().for_each(|h| h.rough = rougher(h.rough, all(h), self.grade.lamps.triangles));
        }
    }
    pub fn loads(&self) -> Vec<(String, f32)> {
        let name = |slot: usize| match slot.checked_sub(SUN) {
            Some(k) => format!("lamp {} side {}", k / IMAGES + 1, k % IMAGES + 1),
            None => format!("sun {} {}", slot / 2 + 1, if slot % 2 == 0 { "still" } else { "moving" }),
        };
        self.loads.iter().enumerate().filter(|l| *l.1 > 0.0).map(|(slot, load)| (name(slot), *load)).collect()
    }
}

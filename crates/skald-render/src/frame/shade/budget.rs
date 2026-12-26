use super::{SUN, Shadows, lists::Answer, look::IMAGES};

const ROUGHEST: f32 = 16.0;

pub fn rougher(rough: f32, share: f32, live: bool) -> f32 {
    match share {
        s if s > 1.0 => (rough * s.sqrt().clamp(1.25, 2.0)).min(ROUGHEST),
        s if s < 0.5 => (rough / if live { 1.1 } else { 1.4 }).max(1.0),
        _ => rough,
    }
}

impl Shadows {
    pub(super) fn keep_to_the_budget(&mut self, now: u64, live: bool) {
        let all = self.lists.answers(now);
        let part = |n: f32, most: u32| if live { n / most as f32 } else { 0.0 };
        for a in &all {
            self.loads[a.slot] = a.load;
            let Some(rough) = self.rough.get_mut(a.slot).filter(|r| **r == a.rough) else { continue };
            let still = a.slot % 2 == 0;
            let most = self.grade.triangles / if still { 2 } else { 6 };
            *rough = rougher(a.rough, a.load.max(part(a.triangles as f32, most)), live);
            self.short[a.slot / 2] |= still && a.load > 1.0 && *rough != a.rough;
        }
        for (k, h) in self.lamps.all.iter_mut().enumerate() {
            let first = SUN + k * IMAGES;
            let mine: Vec<&Answer> = all.iter().filter(|a| (first..first + IMAGES).contains(&a.slot)).collect();
            let Some((h, a)) = h.as_mut().zip(mine.first()).filter(|(h, a)| h.rough == a.rough) else { continue };
            let sum: u32 = mine.iter().map(|a| a.triangles).sum();
            let whole = sum as f32 / mine.len() as f32 * h.look.count() as f32;
            let load = mine.iter().fold(0.0f32, |most, a| most.max(a.load));
            h.rough = rougher(a.rough, load.max(whole / self.grade.lamps.triangles as f32), true);
            let short = |a: &&&Answer| a.load > 1.0 && h.rough != a.rough;
            let again: Vec<usize> = mine.iter().filter(short).map(|a| a.slot - first).collect();
            again.into_iter().for_each(|face| h.draw_again(face));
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

use crate::quality::Level;

const STEPS: f32 = 0.6;
const LEAST: f32 = 1.0 / 62.0;

pub struct Budget {
    ms: f32,
    step: f32,
    left: f32,
    done: [usize; 2],
    pub fine: f32,
}
impl Budget {
    pub fn new(level: Level) -> Self {
        let ms = level.of([0.0, 0.8, 1.3, 2.0, 3.5]);
        Self { ms, step: ms * STEPS, left: 0.0, done: [0; 2], fine: 1.0 }
    }
    pub fn learn(&mut self, times: &[(String, f32)]) {
        let of = |name: &str| times.iter().filter(|t| t.0 == name).map(|t| t.1).sum::<f32>();
        let (steps, view) = (of("flow"), of("smoke"));
        if self.done[1] > 0 && steps > 0.0 {
            self.step += (steps / self.done[1] as f32 - self.step) * 0.1;
        }
        if view > 0.0 {
            let far = self.ms * (1.0 - STEPS) / view;
            self.fine = (self.fine * far.powf(0.1)).clamp(0.35, 1.0);
        }
    }
    pub fn choose(&mut self, owed: &[f32], live: bool) -> Vec<usize> {
        let mut all: Vec<_> = (0..owed.len()).filter(|i| owed[*i] >= LEAST).collect();
        if live {
            let each = self.ms * STEPS;
            self.left = (self.left + each).min((each * 2.0).max(self.step * 1.5));
            let urgent = |i: &usize| owed[*i] / (1.0 + *i as f32 * 0.4);
            all.sort_by(|a, b| urgent(b).total_cmp(&urgent(a)));
            let n = if self.step > 0.0 { (self.left / self.step) as usize } else { all.len() };
            all.truncate(n);
            self.left -= self.step * all.len() as f32;
        } else {
            self.fine = 1.0;
        }
        self.done = [all.len(), self.done[0]];
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn steps(ms: f32) -> [usize; 3] {
        let (mut b, mut owed, mut n) = (Budget::new(Level::High), [0.0f32; 3], [0; 3]);
        for _ in 0..200 {
            owed.iter_mut().for_each(|o| *o += 1.0 / 60.0);
            b.learn(&[("flow".into(), ms * b.done[1] as f32), ("smoke".into(), 0.2)]);
            for i in b.choose(&owed, true) {
                (owed[i], n[i]) = (0.0, n[i] + 1);
            }
        }
        n
    }
    #[test]
    fn cheap_smoke_moves_in_every_frame_and_dear_smoke_takes_turns() {
        assert!(steps(0.2).iter().all(|n| *n > 170), "{:?}", steps(0.2));
        let dear = steps(1.2);
        assert!((160..=215).contains(&dear.iter().sum::<usize>()), "{dear:?}");
        assert!(dear.iter().all(|n| *n > 30), "{dear:?}");
        assert!(steps(9.0).iter().sum::<usize>() > 5);
    }
    #[test]
    fn pictures_do_not_depend_on_how_fast_the_card_is() {
        let mut b = Budget::new(Level::Low);
        b.learn(&[("smoke".into(), 50.0)]);
        assert_eq!(b.choose(&[0.02, 0.001, 0.5], false), [0, 2]);
        assert_eq!(b.fine, 1.0);
    }
    #[test]
    fn a_view_that_takes_too_long_gets_coarser() {
        let mut b = Budget::new(Level::High);
        (0..100).for_each(|_| b.learn(&[("smoke".into(), 4.0)]));
        assert_eq!(b.fine, 0.35);
    }
}

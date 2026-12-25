use super::{Plants, cell::limit};
use glam::Vec3;

const MOST: [f32; 3] = [20_000.0, 30_000.0, 14_000.0];
const EASE: f32 = 0.08;
const LEAP: f32 = 0.3;
const JUMP: f32 = 40.0;

impl Plants {
    pub(super) fn thin(&mut self, eyes: &[Vec3]) {
        let share = self.share / (eyes.len() as f32).sqrt();
        let trees = MOST[2] + (MOST[1] - MOST[2]) * self.amount;
        let amount = self.amount;
        let cells = |grass: bool| self.have.iter().filter(move |c| (c.0.ring == 0) == grass).map(|c| c.1);
        self.limit.resize(eyes.len(), [0.0; 3]);
        self.goal.resize(eyes.len(), ([0.0; 3], Vec3::INFINITY));
        for (((goal, stood), now), eye) in self.goal.iter_mut().zip(&mut self.limit).zip(eyes) {
            let want = [
                limit(cells(true), *eye, MOST[0] * share, |d| thin(d) * amount),
                limit(cells(false), *eye, trees * share, |_| 1.0),
                limit(cells(false).filter(|c| c.rt), *eye, MOST[2] * share, |_| 1.0),
            ];
            if want.iter().zip(&*goal).any(|(a, b)| (a - b).abs() > 0.02 * b) {
                *goal = want;
            }
            let leap = want.iter().zip(&*now).any(|(a, b)| (a - b).abs() > LEAP * a);
            if leap || stood.distance(*eye) >= JUMP {
                *now = *goal;
            }
            *stood = *eye;
        }
    }
    pub(super) fn ease(&mut self) {
        for (now, (goal, _)) in self.limit.iter_mut().zip(&self.goal) {
            for (a, b) in now.iter_mut().zip(goal) {
                *a = if (*a - b).abs() < 0.002 * b { *b } else { *a + (b - *a) * EASE };
            }
        }
    }
}
fn thin(d: f32) -> f32 {
    (1.35 - d * 1.2).min(1.0)
}

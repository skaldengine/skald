//! Wie weit Pflanzen stehen dürfen, damit es nicht zu viele werden: je Kamera eine Grenze, die sich langsam verschiebt.
use super::{Plants, cell::limit};
use glam::Vec3;

/// Mehr davon stehen nicht zugleich um die Kamera, die fernsten bleiben weg: Gras, alles andere, davon für Strahlen
const MOST: [f32; 3] = [20_000.0, 30_000.0, 14_000.0];
/// Dieser Anteil des Wegs zur neuen Grenze je Bild. Springt die Kamera oder fehlt mehr als [`LEAP`], gilt sie sofort
const EASE: f32 = 0.08;
const LEAP: f32 = 0.3;
/// So weit kommt keine Kamera zwischen zwei Blicken, ohne zu springen
const JUMP: f32 = 40.0;

impl Plants {
    /// Damit nicht zu viele stehen, endet alles etwas näher
    pub(super) fn thin(&mut self, eyes: &[Vec3]) {
        // Jedes Bild eines geteilten Bildschirms ist kleiner und kommt mit weniger aus, eine schwache Karte ebenso
        let share = self.share / (eyes.len() as f32).sqrt();
        let trees = MOST[2] + (MOST[1] - MOST[2]) * self.amount;
        let amount = self.amount;
        let cells = |grass: bool| self.have.iter().filter(move |c| (c.0.ring == 0) == grass).map(|c| c.1);
        // Eine neue Kamera hat noch keine Grenze, die sich verschieben könnte
        self.limit.resize(eyes.len(), [0.0; 3]);
        self.goal.resize(eyes.len(), ([0.0; 3], Vec3::INFINITY));
        for (((goal, stood), now), eye) in self.goal.iter_mut().zip(&mut self.limit).zip(eyes) {
            let want = [
                limit(cells(true), *eye, MOST[0] * share, |d| thin(d) * amount),
                limit(cells(false), *eye, trees * share, |_| 1.0),
                limit(cells(false).filter(|c| c.rt), *eye, MOST[2] * share, |_| 1.0),
            ];
            // Kleine Schwankungen sähe man nur als Unruhe am Rand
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
    /// Die Grenzen wandern, sonst wüchse und schrumpfte alles an ihrem Rand auf einen Schlag
    pub(super) fn ease(&mut self) {
        for (now, (goal, _)) in self.limit.iter_mut().zip(&self.goal) {
            for (a, b) in now.iter_mut().zip(goal) {
                *a = if (*a - b).abs() < 0.002 * b { *b } else { *a + (b - *a) * EASE };
            }
        }
    }
}
/// Weiter weg steht Gras dünner, wie in `look` in shaders/fields.slang
fn thin(d: f32) -> f32 {
    (1.35 - d * 1.2).min(1.0)
}

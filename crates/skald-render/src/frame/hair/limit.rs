//! Obergrenze in Millisekunden: Braucht die Karte für die Haare länger, werden es weniger und dafür breitere, bis es
//! passt. Nur im laufenden Spiel, Bilder und Aufnahmen bleiben immer gleich.
use super::plan;
use crate::Level;
use skald_gpu::Gpu;

/// So lange dürfen alle Haare eines Bildes brauchen
pub fn most_ms(q: Level) -> f32 {
    q.of([0.0, 0.6, 1.0, 1.8, 3.5])
}
/// So viele Bilder nach dem letzten Wachsen sagt die Messung noch nichts über das Zeichnen
const LAG: u32 = 8;
/// Weniger als dieser Teil werden es nie, sonst wäre das Fell weg
const LEAST: f32 = 0.2;

pub struct Limit {
    share: f32,
    calm: u32,
}
impl Default for Limit {
    fn default() -> Self {
        Self { share: 1.0, calm: 0 }
    }
}
impl Limit {
    /// So viele Haare darf dieses Bild zeichnen. `grows`: Darin wachsen auch welche
    pub fn most(&mut self, gpu: &Gpu, q: Level, live: bool, grows: bool) -> u32 {
        if !live {
            *self = Self::default();
            return plan::most(q);
        }
        self.calm = if grows { 0 } else { self.calm.saturating_add(1) };
        if self.calm > LAG {
            let of = |n: &str| ["hair", "hair shadow"].contains(&n);
            let ms = gpu.timings.lock().iter().filter(|t| of(&t.0)).map(|t| t.1).sum::<f32>();
            self.share = next(self.share, ms, most_ms(q));
        }
        (plan::most(q) as f32 * self.share) as u32
    }
}
/// Schnell herunter, langsam wieder herauf: Dass die Haare schmaler werden, soll niemand sehen
fn next(share: f32, ms: f32, most: f32) -> f32 {
    let to = match ms {
        ms if ms > most => share * (most / ms).max(0.93),
        ms if ms < most * 0.85 => share * 1.01,
        _ => share,
    };
    to.clamp(LEAST, 1.0)
}

#[test]
fn too_slow_hair_gets_fewer_until_it_fits() {
    // Eine Karte, auf der alle Haare 3 ms brauchen, davon eine halbe in jedem Fall
    let cost = |share: f32| 0.5 + 2.5 * share;
    let mut share = 1.0;
    for _ in 0..200 {
        share = next(share, cost(share), 1.8);
    }
    assert!((1.8 * 0.8..=1.81).contains(&cost(share)), "{share} {}", cost(share));
    let calm = next(share, cost(share), 1.8);
    assert_eq!(next(calm, cost(calm), 1.8), calm);
    assert_eq!(next(1.0, 0.3, 1.8), 1.0);
    assert_eq!(next(LEAST, 50.0, 1.8), LEAST);
    assert_eq!(most_ms(Level::Off), 0.0);
}

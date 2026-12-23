//! Zeiten der Grafikkarte über mehrere Bilder desselben Moments mitteln.
use super::{Engine, Eye};
use anyhow::Result;

/// Mittlere Zeiten in ms
pub struct Times {
    pub passes: Vec<(String, f32)>,
    /// Das ganze Bild. Was nebeneinander läuft, zählt nur einmal, also weniger als die Summe der Abschnitte
    pub total: f32,
}
pub fn measure(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Times> {
    let mut sum: Vec<(String, f32)> = vec![];
    let mut all = 0.0;
    // Steht das Spiel auf einem Schnitt, begänne sonst jedes Bild ohne Vorwissen
    let cut = std::mem::replace(&mut e.game.world.borrow_mut().cut, false);
    for i in 0..frames + 4 {
        e.draw(None, eye)?;
        if i < 4 {
            continue;
        }
        all += e.gpu_ms() / frames as f32;
        for (n, t) in e.timings() {
            match sum.iter_mut().find(|x| x.0 == n) {
                Some(x) => x.1 += t / frames as f32,
                None => sum.push((n, t / frames as f32)),
            }
        }
    }
    e.game.world.borrow_mut().cut = cut;
    Ok(Times { passes: sum, total: all })
}
/// Auf zwei Stellen gerundet für die Ausgabe
pub fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

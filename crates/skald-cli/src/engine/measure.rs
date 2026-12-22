//! Zeiten der Grafikkarte über mehrere Bilder desselben Moments mitteln.
use super::{Engine, Eye};
use anyhow::Result;

/// Mittlere Zeiten je Abschnitt in ms
pub fn measure(e: &mut Engine, eye: &Eye, frames: u32) -> Result<Vec<(String, f32)>> {
    let mut sum: Vec<(String, f32)> = vec![];
    // Steht das Spiel auf einem Schnitt, begänne sonst jedes Bild ohne Vorwissen
    let cut = std::mem::replace(&mut e.game.world.borrow_mut().cut, false);
    for i in 0..frames + 4 {
        e.draw(None, eye)?;
        if i < 4 {
            continue;
        }
        for (n, t) in e.timings() {
            match sum.iter_mut().find(|x| x.0 == n) {
                Some(x) => x.1 += t / frames as f32,
                None => sum.push((n, t / frames as f32)),
            }
        }
    }
    e.game.world.borrow_mut().cut = cut;
    Ok(sum)
}
/// Alle Abschnitte zusammen in ms
pub fn total(t: &[(String, f32)]) -> f32 {
    t.iter().map(|x| x.1).sum()
}
/// Auf zwei Stellen gerundet für die Ausgabe
pub fn r2(v: f32) -> f64 {
    (v as f64 * 100.0).round() / 100.0
}

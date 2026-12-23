//! Sprache: Lippenbewegungen aus einem Klang, wahlweise mit seinem Text, und eine einfache eigene Stimme.
//! Alles läuft vorab beim Aufbereiten und ohne Netz.
mod align;
mod dsp;
mod english;
mod german;
mod lips;
mod model;
mod phones;
mod silent;
#[cfg(test)]
mod tests;
mod text;
mod voice;

pub use align::Seg;
pub use lips::{LIPS_VERSION, Lips, STRESS};
pub use phones::LIPS;
pub use silent::lips_of;
pub use text::{Lang, guess, parse, spell};
pub use voice::{Voice, speak};

/// Lippen zu einem Klang. `x`: Mono mit `rate` Hz. Passt der Text nicht zum Klang, zählt nur der Klang.
pub fn lips(x: &[f32], rate: f32, text: Option<(&str, Option<Lang>)>) -> Lips {
    let f = dsp::frames(&dsp::resample(x, rate, dsp::RATE));
    if f.len() < 8 {
        return Lips::default();
    }
    Lips::shape(&segments(&f, text), &f)
}
fn segments(f: &[dsp::Frame], text: Option<(&str, Option<Lang>)>) -> Vec<Seg> {
    let words = text.map(|(t, l)| parse(t, l.unwrap_or_else(|| guess(t)))).filter(|w| !w.is_empty());
    let found = words.map(|w| align::with_text(f, &w)).filter(|s| !s.is_empty());
    found.unwrap_or_else(|| align::without_text(f))
}

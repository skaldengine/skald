//! Die Tür: wie aus Fremden Mitspieler werden, und die Plätze, auf denen sie sitzen.
//!
//! Erst beweist ein Fremder mit einem Keks, dass seine Adresse stimmt, bis dahin merkt sich der Server nichts und
//! antwortet mit weniger, als er bekam. Dann folgt Noise `NXpsk2`, danach ist alles verschlüsselt.
pub(crate) mod greet;
mod guest;
mod host;
mod pass;
mod seat;
#[cfg(test)]
mod tests;

pub use greet::{Info, ask, is_wave, read_ask, read_tell, tell, wave};
pub use guest::{Guest, Phase, Wish};
pub use host::{Host, News, Rules};
pub use pass::{Pass, stamp};

use crate::secret::Key;

/// Meistens ist kein Passwort gesetzt, dann rechnen beide mit Nullen
pub fn password(text: &str) -> Key {
    if text.is_empty() { [0; 32] } else { crate::secret::from_text("skald password", text) }
}
/// Nummer aus einem Namen, zum Beispiel dem des Spiels
pub fn number(text: &str) -> u64 {
    let s = crate::secret::seal(&[0; 32], b"number", &[text.as_bytes()]);
    s.iter().take(8).fold(0, |n, b| n << 8 | *b as u64)
}
/// Längster Name eines Spielers in Bytes
pub const NAME: usize = 32;
/// Name ohne Steuerzeichen, nicht leer und kurz genug
pub fn tidy(name: &str) -> String {
    let mut s = String::new();
    for c in name.trim().chars().filter(|c| !c.is_control()) {
        if s.len() + c.len_utf8() > NAME {
            break;
        }
        s.push(c);
    }
    if s.is_empty() { "Player".into() } else { s }
}

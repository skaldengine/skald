//! Die Tür: wie aus Fremden Mitspieler werden, und die Plätze, auf denen sie sitzen.
//!
//! Erst beweist ein Fremder mit einem Keks, dass seine Adresse stimmt, bis dahin merkt sich der Server nichts und
//! antwortet mit weniger, als er bekam. Dann folgt Noise `NXpsk2`, danach ist alles verschlüsselt.
mod folk;
pub(crate) mod greet;
mod guest;
mod host;
mod packs;
mod pass;
mod seat;
#[cfg(test)]
mod tests;
mod wish;

pub use folk::{Bar, Folk, Who, house, own_of, person, today};
pub use greet::{Info, TAGS, ask, is_wave, read_ask, read_tell, tell, wave};
pub use guest::{Guest, Phase};
pub use host::{Host, News, Rules};
pub use packs::Pack;
pub use pass::{Pass, stamp};
pub(crate) use seat::Gate;
pub use seat::home;
pub use wish::Wish;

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
/// Abschied eines Servers, nach dem es bei seinem Nachfolger weitergeht
pub const LEFT: &str = "host left";
/// Abschied eines Servers, der gleich wieder da ist: Wer einen Platz hatte, klopft weiter an
pub const RESTART: &str = "the server restarts";
/// Längster Name eines Spielers in Bytes
pub const NAME: usize = 32;
/// Zeichen, die niemand sieht oder die den Text danach umdrehen: Damit täuscht man andere über einen Namen
fn is_sly(c: char) -> bool {
    let hidden = ['\u{200b}'..='\u{200f}', '\u{2028}'..='\u{202e}', '\u{2060}'..='\u{206f}'];
    c.is_control() || matches!(c, '\u{ad}' | '\u{61c}' | '\u{feff}') || hidden.iter().any(|r| r.contains(&c))
}
/// Text eines Fremden, so wie man ihn zeigen kann
pub(crate) fn plain(text: &str) -> String {
    text.chars().filter(|c| !is_sly(*c)).collect::<String>().trim().into()
}
/// Dasselbe für etwas, das ein Spiel irgendwo anzeigt: Eine spitze Klammer könnte dort Farben oder Symbole einsetzen
pub(crate) fn bare(text: &str) -> String {
    plain(text).replace('<', "‹")
}
/// Text aus einer Nachricht: Zeilen bleiben, was unsichtbar steuert oder die Schreibrichtung umdreht, fällt weg
pub fn clean(text: String) -> String {
    let bad = |c: char| {
        (c.is_control() && !matches!(c, '\n' | '\t')) || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    if text.contains(bad) { text.replace(bad, "") } else { text }
}
/// Name ohne Steuerzeichen, nicht leer und kurz genug
pub fn tidy(name: &str) -> String {
    let mut s = String::new();
    for c in bare(name).chars() {
        if s.len() + c.len_utf8() > NAME {
            break;
        }
        s.push(c);
    }
    if s.is_empty() { "Player".into() } else { s }
}

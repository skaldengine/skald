//! Was auf den Tasten steht: auf einer deutschen Tastatur heißt `KeyY` „Z“ und `BracketLeft` „Ü“.
use std::collections::HashMap;
use winit::event::KeyEvent;

/// Wie es auf der Taste steht. „ß“ bleibt, groß wären es zwei Buchstaben
fn big(t: &str) -> String {
    let b = t.to_uppercase();
    if b.chars().count() == 1 { b } else { t.into() }
}

/// Beschriftung aller Zeichentasten auf der jetzigen Tastatur. Tasten mit Wörtern benennt der Spielkern
#[cfg(windows)]
pub fn keyboard_names() -> HashMap<String, String> {
    use winit::{
        keyboard::{KeyCode as K, PhysicalKey},
        platform::scancode::PhysicalKeyExtScancode,
    };
    const CODES: [K; 49] = [
        K::KeyA,
        K::KeyB,
        K::KeyC,
        K::KeyD,
        K::KeyE,
        K::KeyF,
        K::KeyG,
        K::KeyH,
        K::KeyI,
        K::KeyJ,
        K::KeyK,
        K::KeyL,
        K::KeyM,
        K::KeyN,
        K::KeyO,
        K::KeyP,
        K::KeyQ,
        K::KeyR,
        K::KeyS,
        K::KeyT,
        K::KeyU,
        K::KeyV,
        K::KeyW,
        K::KeyX,
        K::KeyY,
        K::KeyZ,
        K::Digit0,
        K::Digit1,
        K::Digit2,
        K::Digit3,
        K::Digit4,
        K::Digit5,
        K::Digit6,
        K::Digit7,
        K::Digit8,
        K::Digit9,
        K::Minus,
        K::Equal,
        K::BracketLeft,
        K::BracketRight,
        K::Backslash,
        K::IntlBackslash,
        K::Semicolon,
        K::Quote,
        K::Backquote,
        K::Comma,
        K::Period,
        K::Slash,
        K::IntlRo,
    ];
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetKeyNameTextW(param: i32, text: *mut u16, size: i32) -> i32;
    }
    let name = |c: K| {
        let scan = PhysicalKey::Code(c).to_scancode()?;
        let mut b = [0u16; 32];
        let n = unsafe { GetKeyNameTextW((scan << 16) as i32, b.as_mut_ptr(), b.len() as i32) };
        let t = String::from_utf16_lossy(&b[..n.max(0) as usize]);
        // Akzente ohne Buchstaben nennt Windows beim Namen, der ist zu lang für ein Tastensymbol
        (t.chars().count() == 1).then(|| (format!("{c:?}"), big(&t)))
    };
    CODES.into_iter().filter_map(name).collect()
}
/// Hier steht es schon alles in [`keyboard_names`]
#[cfg(windows)]
pub fn learn(_: &KeyEvent) -> bool {
    false
}
/// Andere Systeme verraten es erst beim Tippen. Was noch niemand gedrückt hat, trägt die amerikanische Beschriftung
#[cfg(not(windows))]
static HEARD: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(vec![]);
#[cfg(not(windows))]
pub fn keyboard_names() -> HashMap<String, String> {
    HEARD.lock().unwrap().iter().cloned().collect()
}
/// Merkt sich, was auf der gedrückten Taste steht. `true`: Das war neu
#[cfg(not(windows))]
pub fn learn(e: &KeyEvent) -> bool {
    use winit::{
        keyboard::{Key, PhysicalKey},
        platform::modifier_supplement::KeyEventExtModifierSupplement,
    };
    let PhysicalKey::Code(c) = e.physical_key else { return false };
    let text = match e.key_without_modifiers() {
        Key::Character(t) => t.to_string(),
        Key::Dead(Some(c)) => c.to_string(),
        _ => return false,
    };
    let code = format!("{c:?}");
    // Die Tasten des Ziffernblocks und die mit Wörtern benennt der Spielkern
    let plain = text.chars().count() == 1 && !text.contains(|c: char| c.is_whitespace() || c.is_control());
    if !plain || code.starts_with("Numpad") {
        return false;
    }
    let (new, mut all) = ((code, big(&text)), HEARD.lock().unwrap());
    if all.contains(&new) {
        return false;
    }
    all.retain(|k| k.0 != new.0);
    all.push(new);
    true
}
#[cfg(test)]
mod tests {
    #[test]
    fn a_label_stays_one_letter() {
        assert_eq!(["z", "ü", "ß", "+"].map(super::big), ["Z", "Ü", "ß", "+"]);
    }
}

//! Was auf den Tasten steht: auf einer deutschen Tastatur heißt `KeyY` „Z“ und `BracketLeft` „Ü“.
use std::collections::HashMap;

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
        (t.chars().count() == 1).then(|| (format!("{c:?}"), t.to_uppercase()))
    };
    CODES.into_iter().filter_map(name).collect()
}
/// Andere Systeme verraten es erst beim Tippen, dann gilt die amerikanische Beschriftung
#[cfg(not(windows))]
pub fn keyboard_names() -> HashMap<String, String> {
    HashMap::new()
}

//! Die Farben des Editors. Kein Bereich mischt sich eigene.
use egui::Color32;

const fn c(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub const fn shade(a: u8) -> Color32 {
    Color32::from_black_alpha(a)
}

/// Fugen zwischen den Bereichen und Fensterrand
pub const GAP: Color32 = c(0x0a0d12);
/// Fläche eines Bereichs
pub const PANEL: Color32 = c(0x14181f);
/// Jede zweite Zeile
pub const STRIPE: Color32 = c(0x171c24);
/// Werkzeugleisten, Köpfe, Knöpfe
pub const RAISED: Color32 = c(0x1d232d);
pub const HOVER: Color32 = c(0x283040);
pub const PRESSED: Color32 = c(0x323c4f);
/// Vertieft: Eingabefelder, Balken
pub const WELL: Color32 = c(0x0c1016);
pub const POPUP: Color32 = c(0x191e27);
/// Feine und deutliche Linien
pub const LINE: Color32 = c(0x222936);
pub const EDGE: Color32 = c(0x364154);

pub const BRIGHT: Color32 = c(0xf2f5fa);
pub const TEXT: Color32 = c(0xcbd3df);
pub const WEAK: Color32 = c(0x8693a7);
pub const FAINT: Color32 = c(0x566277);

/// Laternenlicht: aktiv, ausgewählt, wichtig
pub const ACCENT: Color32 = c(0xf2b266);
pub const ACCENT_DIM: Color32 = c(0x9a7040);
/// Schrift auf [`ACCENT`]
pub const ON_ACCENT: Color32 = c(0x1b1408);
/// Ausgewählte Zeile
pub const SELECT: Color32 = c(0x3b3225);
pub const LINK: Color32 = c(0x8fb8f6);
/// Schlüssel und Befehle im Text
pub const CODE: Color32 = c(0xe2c08d);

pub const GOOD: Color32 = c(0x79c98a);
pub const WARN: Color32 = c(0xe9c46a);
pub const BAD: Color32 = c(0xf0716b);

/// Achsen: x, y, z
pub const AXES: [Color32; 3] = [c(0xf0525f), c(0x8bcf4a), c(0x4c93ff)];
/// Fremde Änderung, z. B. von einem Agenten
pub const AGENT: Color32 = c(0xb59bff);

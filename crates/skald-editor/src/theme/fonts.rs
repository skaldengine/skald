//! Schriften: Inter in zwei Stärken, JetBrains Mono, Symbole in Linie und Fläche.
use egui::{FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText, epaint::text::VariationCoords};
use egui_phosphor::Variant;

const INTER: &[u8] = include_bytes!("../../assets/Inter.ttf");
const MONO: &[u8] = include_bytes!("../../assets/JetBrainsMono.ttf");
const BOLD: &str = "inter bold";
const SOLID: &str = "icons solid";

pub fn install(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    let weight = |b: &'static [u8], w: f32| {
        let coords = VariationCoords::new([(b"wght", w)]);
        FontData::from_static(b).tweak(FontTweak { coords, ..Default::default() })
    };
    // Symbole sitzen sonst zu hoch neben der Schrift
    let sign = |v: Variant| {
        FontData::from_static(v.font_bytes()).tweak(FontTweak {
            scale: 1.16,
            y_offset_factor: 0.09,
            ..Default::default()
        })
    };
    for (n, d) in [
        ("inter", weight(INTER, 430.0)),
        (BOLD, weight(INTER, 620.0)),
        ("mono", weight(MONO, 420.0)),
        ("icons", sign(Variant::Regular)),
        (SOLID, sign(Variant::Fill)),
    ] {
        f.font_data.insert(n.into(), d.into());
    }
    let mut set = |k: FontFamily, l: &[&str]| f.families.insert(k, l.iter().map(|s| s.to_string()).collect());
    set(FontFamily::Proportional, &["inter", "icons"]);
    set(FontFamily::Monospace, &["mono", "icons"]);
    set(FontFamily::Name(BOLD.into()), &[BOLD, "icons"]);
    set(FontFamily::Name(SOLID.into()), &[SOLID, "inter"]);
    ctx.set_fonts(f);
}

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}
/// Halbfett
pub fn strong(t: impl Into<String>) -> RichText {
    RichText::new(t).family(FontFamily::Name(BOLD.into()))
}
pub fn small(t: impl Into<String>) -> RichText {
    RichText::new(t).size(11.0)
}
/// Symbol in der üblichen Größe
pub fn icon(i: &str) -> RichText {
    RichText::new(i).size(15.0)
}
/// Gefülltes Symbol
pub fn solid(i: &str) -> RichText {
    RichText::new(i).size(15.0).family(FontFamily::Name(SOLID.into()))
}

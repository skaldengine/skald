use egui::Color32;

const fn c(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub const fn shade(a: u8) -> Color32 {
    Color32::from_black_alpha(a)
}

macro_rules! colors {
    ($($name:ident: $dark:literal,)*) => {
        pub struct Colors {
            $($name: Color32,)*
        }
        const DARK: Colors = Colors { $($name: c($dark),)* };
        $(pub fn $name() -> Color32 {
            now().$name
        })*
    };
}
colors! {
    gap: 0x111113,
    panel: 0x1b1b1e,
    stripe: 0x1f1f22,
    raised: 0x26262a,
    hover: 0x303035,
    pressed: 0x3b3b41,
    well: 0x151517,
    field: 0x26262a,
    popup: 0x1e1e21,
    line: 0x2b2b30,
    edge: 0x55555d,
    rim: 0x3b3b41,

    bright: 0xffffff,
    text: 0xededef,
    weak: 0xa5a5ad,
    faint: 0x8f8f98,

    accent: 0xf2a541,
    accent_dim: 0xa8732e,
    on_accent: 0x131315,
    select: 0x3a2a12,
    on_select: 0xf5bd74,
    link: 0x8fb8f6,
    code: 0xe2c08d,

    good: 0x7fd19a,
    warn: 0xe9c46a,
    bad: 0xff8a80,
    agent: 0xb59bff,

    red: 0xf0616c,
    green: 0x8bcf4a,
    blue: 0x5c9cff,
}
fn now() -> &'static Colors {
    &DARK
}
pub fn axes() -> [Color32; 3] {
    [red(), green(), blue()]
}

pub mod picture {
    use super::c;
    use egui::Color32;

    pub const ACCENT: Color32 = c(0xf2a541);
    pub const BRIGHT: Color32 = c(0xf7f7f8);
    pub const GOOD: Color32 = c(0x7fd19a);
    pub const WARN: Color32 = c(0xe9c46a);
    pub const BAD: Color32 = c(0xff7a70);
    pub const LINK: Color32 = c(0x8fb8f6);
    pub const AGENT: Color32 = c(0xb59bff);
    pub const AXES: [Color32; 3] = [c(0xf0525f), c(0x8bcf4a), c(0x4c93ff)];
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(c: Color32) -> f32 {
        let part = |v: u8| egui::ecolor::linear_f32_from_gamma_u8(v);
        0.2126 * part(c.r()) + 0.7152 * part(c.g()) + 0.0722 * part(c.b())
    }
    #[test]
    fn every_text_can_be_read_on_every_ground() {
        for (ground, below) in [("panel", panel()), ("popup", popup()), ("gap", gap()), ("field", field())] {
            for (name, ink) in [("text", text()), ("weak", weak()), ("faint", faint()), ("accent", accent())] {
                let contrast = (light(ink) + 0.05) / (light(below) + 0.05);
                assert!(contrast >= 4.5, "{name} on {ground}: {contrast:.2}");
            }
        }
        assert!((light(on_select()) + 0.05) / (light(select()) + 0.05) >= 4.5);
    }
}

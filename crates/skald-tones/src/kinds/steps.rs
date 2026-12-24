//! Schritte: Ferse, dann Ballen, beide mit dem, was der Boden dazu sagt. Dazu Springen, Landen und Eintauchen.
use crate::{
    buf::{Buf, bump, hit},
    kit::Kit,
};
use skald_sound::dsp::Shape;

/// Was ein Boden beiträgt. `[.., Lautstärke]`, 0 = nichts davon
pub struct Ground {
    /// Dumpfer Stoß: Höhe, Dauer
    thump: [f32; 3],
    /// Harter Aufschlag: Höhe, Dauer
    click: [f32; 3],
    /// Körner: Zahl, tiefste und höchste Stelle, längstes in ms
    grit: [f32; 5],
    /// Rauschen beim Abrollen: Höhe, Dauer
    hiss: [f32; 3],
    /// Der Boden klingt mit: Körper der Engine, Tonhöhe, Nachklingen, Lautstärke
    body: Option<(&'static str, f32, f32, f32)>,
    /// Blasen und Spritzer
    wet: f32,
}
const DRY: Ground =
    Ground { thump: [90.0, 0.02, 0.5], click: [0.0; 3], grit: [0.0; 5], hiss: [0.0; 3], body: None, wet: 0.0 };
pub const STONE: Ground = Ground {
    thump: [95.0, 0.018, 0.55],
    click: [2500.0, 0.004, 0.8],
    grit: [10.0, 2500.0, 7000.0, 4.0, 0.22],
    body: Some(("stone", 0.8, 0.3, 0.45)),
    ..DRY
};
pub const WOOD: Ground = Ground {
    thump: [112.0, 0.032, 0.8],
    click: [1400.0, 0.005, 0.45],
    grit: [4.0, 1500.0, 4000.0, 4.0, 0.08],
    body: Some(("wood", 0.72, 0.6, 0.75)),
    ..DRY
};
pub const METAL: Ground =
    Ground { thump: [140.0, 0.02, 0.35], click: [3400.0, 0.005, 0.6], body: Some(("metal", 0.62, 0.05, 0.5)), ..DRY };
pub const GRAVEL: Ground = Ground { thump: [90.0, 0.02, 0.35], grit: [70.0, 1500.0, 7000.0, 7.0, 0.9], ..DRY };
pub const SAND: Ground =
    Ground { thump: [78.0, 0.025, 0.35], grit: [44.0, 3000.0, 9000.0, 2.0, 0.22], hiss: [2400.0, 0.045, 0.7], ..DRY };
pub const GRASS: Ground =
    Ground { thump: [84.0, 0.026, 0.5], grit: [26.0, 3200.0, 9000.0, 4.0, 0.3], hiss: [4000.0, 0.045, 0.5], ..DRY };
pub const EARTH: Ground =
    Ground { thump: [80.0, 0.03, 0.9], click: [650.0, 0.008, 0.4], grit: [15.0, 900.0, 3500.0, 5.0, 0.22], ..DRY };
pub const SNOW: Ground =
    Ground { thump: [74.0, 0.03, 0.3], grit: [130.0, 800.0, 3600.0, 7.0, 0.9], hiss: [1700.0, 0.055, 0.4], ..DRY };
pub const WATER: Ground = Ground { thump: [88.0, 0.03, 0.45], hiss: [1500.0, 0.05, 0.6], wet: 0.9, ..DRY };
pub const MUD: Ground = Ground { thump: [70.0, 0.045, 0.8], hiss: [560.0, 0.05, 0.6], wet: 0.45, ..DRY };
pub const LEAVES: Ground =
    Ground { thump: [84.0, 0.025, 0.35], grit: [64.0, 2000.0, 9000.0, 8.0, 0.9], hiss: [4800.0, 0.05, 0.3], ..DRY };
pub const CARPET: Ground = Ground { thump: [92.0, 0.026, 0.9], hiss: [850.0, 0.018, 0.35], ..DRY };

/// Länger klingt kein Boden nach, auch ein Gitterrost nicht: Der Fuß steht ja darauf
const LONG: f32 = 0.5;

/// Ein Fuß kommt auf: `secs` lang drückt er, erst dann liegt er ruhig
fn foot(k: &mut Kit, g: &Ground, secs: f32, power: f32) -> Buf {
    let mut o = k.still(secs);
    let [hz, d, loud] = g.thump;
    o.lay(0.0, loud, k.thump(hz, d));
    let [hz, d, loud] = g.click;
    if loud > 0.0 {
        o.lay(0.0, loud * (0.5 + k.hard), k.slap(hz, 0.9, d));
    }
    if let Some((what, tone, ring, loud)) = g.body {
        let tone = k.near(tone, 0.1);
        o.lay(
            0.001,
            loud,
            k.strike(what, power, tone, ring, 0.25 + 0.5 * k.hard)
                .env(|t| 1.0 - (t / LONG - 0.5).clamp(0.0, 0.5) * 2.0),
        );
    }
    let [n, lo, hi, ms, loud] = g.grit;
    if loud > 0.0 {
        let n = k.near(n, 0.2) as usize;
        // Die meisten Körner geben gleich am Anfang nach
        o.lay(0.002, loud, k.grains(n, secs, [lo, hi], [0.5, ms], |u| u * u * 0.9));
    }
    let [hz, d, loud] = g.hiss;
    if loud > 0.0 {
        let hz = k.near(hz, 0.15);
        let b = k.noise(secs + d * 3.0).sweep(Shape::Bandpass, 0.7, |t| hz * (1.15 - 1.5 * t).max(0.5));
        o.lay(0.0, loud, b.env(move |t| hit(t, 0.012, d)));
    }
    if g.wet > 0.0 {
        let b = k.bubbles(18, secs + 0.08, [380.0, 2600.0], |u| 0.12 + 0.88 * u * u.sqrt());
        o.lay(0.0, g.wet * 0.7, b);
        o.lay(0.006, g.wet * 0.5, k.grains(40, secs + 0.05, [1800.0, 8000.0], [0.6, 3.0], |u| u * u));
    }
    o
}
pub fn step(k: &mut Kit, g: &Ground) -> Buf {
    let mut o = k.still(0.3);
    let (gap, second) = (k.rnd(0.075, 0.115), k.rnd(0.35, 0.6));
    o.lay(0.0, 1.0, foot(k, g, 0.10, 0.6));
    o.lay(gap, second, foot(k, g, 0.13, 0.3));
    o
}
pub fn land(k: &mut Kit) -> Buf {
    let mut o = k.still(0.4);
    o.lay(0.0, 1.0, k.thump(72.0, 0.055));
    o.lay(0.0, 0.5, foot(k, &EARTH, 0.14, 0.9));
    o.lay(0.03, 0.35, foot(k, &EARTH, 0.12, 0.9));
    o.lay(0.01, 0.22, k.flow("cloth", [0.9, 0.8, 0.6, 0.6], 0.22).env(|t| hit(t, 0.02, 0.06)));
    o
}
pub fn jump(k: &mut Kit) -> Buf {
    let mut o = k.still(0.32);
    o.lay(0.0, 0.5, foot(k, &EARTH, 0.08, 0.5));
    let b = k.noise(0.3).sweep(Shape::Bandpass, 1.1, |t| 500.0 + 2600.0 * t);
    o.lay(0.02, 0.8, b.env(|t| bump(t, 0.09, 0.055)));
    o.lay(0.02, 0.3, k.flow("cloth", [0.8, 1.1, 0.7, 0.4], 0.25).env(|t| hit(t, 0.03, 0.06)));
    o
}
/// Etwas fällt ins Wasser: Aufschlag, dann schließt sich das Loch, dann Tropfen
pub fn splash(k: &mut Kit) -> Buf {
    let mut o = k.still(1.4);
    o.lay(0.0, 0.7, k.thump(70.0, 0.06));
    let b = k.noise(1.2).sweep(Shape::Bandpass, 0.6, |t| 2600.0 * (-t * 3.0).exp() + 700.0);
    o.lay(0.0, 1.0, b.env(|t| hit(t, 0.012, 0.13)));
    o.lay(0.09, 0.75, k.bubbles(50, 0.7, [180.0, 1500.0], |u| u * u));
    o.lay(0.15, 0.35, k.grains(120, 1.1, [2200.0, 8500.0], [0.6, 3.5], |u| u * u));
    o.lay(0.2, 0.3, k.bubbles(26, 1.1, [900.0, 3200.0], |u| u));
    o
}

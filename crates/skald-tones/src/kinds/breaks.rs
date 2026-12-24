//! Es geht entzwei: Holz, Glas, Stein, Krüge, Blech, Mauern, Stoff, Eis.
use crate::{
    buf::{Buf, hit},
    kit::Kit,
};
use skald_sound::dsp::Shape;

/// `n` Stücke fallen: Schläge der Engine, die leiser, heller und dichter werden
fn falling(k: &mut Kit, what: &str, n: usize, from: f32, secs: f32, tone: [f32; 2]) -> Buf {
    let mut o = k.still(from + secs);
    for _ in 0..n {
        let u = k.rnd(0.0, 1.0);
        let (at, tone, power) = (from + secs * u * u, k.pick(tone), k.rnd(0.2, 0.7));
        let hard = k.rnd(0.5, 1.0);
        o.lay(at, power * (1.0 - 0.75 * u), k.strike(what, power, tone, 0.2, hard));
    }
    o
}
/// Knacken: kurze Risse, am Anfang dicht
fn cracks(k: &mut Kit, n: usize, secs: f32, hz: [f32; 2]) -> Buf {
    let mut o = k.still(secs);
    for _ in 0..n {
        let (u, f, g) = (k.rnd(0.0, 1.0), k.pick(hz), k.rnd(0.2, 1.0));
        let d = k.rnd(0.002, 0.010);
        o.lay(secs * u.powf(1.6), g * (1.0 - 0.6 * u), k.slap(f, 0.8, d));
    }
    o
}
pub fn wood(k: &mut Kit) -> Buf {
    let mut o = k.still(1.1);
    o.lay(0.0, 0.9, k.strike("wood", 1.0, 0.6, 0.5, 1.0));
    o.lay(0.0, 0.7, k.thump(95.0, 0.05));
    o.lay(0.0, 1.0, cracks(k, 26, 0.32, [700.0, 4200.0]));
    o.lay(0.02, 0.45, k.noise(0.4).band(1900.0, 0.6).env(|t| hit(t, 0.004, 0.06)));
    o.lay(0.0, 0.5, falling(k, "wood", 9, 0.18, 0.75, [1.0, 2.6]));
    o
}
pub fn glass(k: &mut Kit) -> Buf {
    let mut o = k.still(1.5);
    o.lay(0.0, 0.9, k.slap(5200.0, 0.4, 0.012));
    o.lay(0.0, 0.8, k.strike("glass", 1.0, 0.7, 0.2, 1.0));
    o.lay(0.0, 0.7, k.noise(0.5).band(7000.0, 0.7).env(|t| hit(t, 0.001, 0.05)));
    o.lay(0.0, 1.0, falling(k, "glass", 34, 0.03, 1.1, [0.8, 2.8]));
    o.lay(0.05, 0.3, k.grains(150, 1.0, [5000.0, 13000.0], [0.6, 3.0], |u| u * u));
    o
}
pub fn stone(k: &mut Kit) -> Buf {
    let mut o = k.still(1.6);
    o.lay(0.0, 1.0, k.strike("stone", 1.0, 0.55, 0.6, 0.9));
    o.lay(0.0, 0.9, k.thump(68.0, 0.09));
    o.lay(0.0, 0.7, cracks(k, 18, 0.22, [500.0, 3200.0]));
    o.lay(0.0, 0.7, falling(k, "stone", 20, 0.10, 1.2, [0.7, 2.4]));
    o.lay(0.06, 0.35, k.grains(170, 1.3, [900.0, 5000.0], [1.0, 6.0], |u| u * u));
    o
}
/// Krug, Teller, Ziegel
pub fn pot(k: &mut Kit) -> Buf {
    let mut o = k.still(1.0);
    o.lay(0.0, 0.8, k.strike("glass", 0.9, 0.36, 0.0, 0.7));
    o.lay(0.0, 0.8, k.strike("stone", 0.9, 1.5, 0.3, 1.0));
    o.lay(0.0, 0.6, k.slap(2600.0, 0.5, 0.010));
    o.lay(0.0, 0.9, falling(k, "stone", 14, 0.05, 0.65, [2.0, 4.0]));
    o.lay(0.0, 0.5, falling(k, "glass", 9, 0.06, 0.6, [0.4, 0.8]));
    o
}
/// Blech reißt und kippt
pub fn metal(k: &mut Kit) -> Buf {
    let mut o = k.still(1.6);
    let hz = k.near(310.0, 0.15);
    let scream = k.rough(0.6, hz, |t| hz * (1.0 + 0.5 * (t * 13.0).sin() * t)).band(hz * 4.2, 1.8).drive(2.0);
    o.lay(0.0, 0.45, scream.env(|t| hit(t, 0.03, 0.16)));
    o.lay(0.0, 1.0, k.strike("metal", 1.0, 0.5, 0.2, 1.0).env(|t| (-t / 0.5).exp()));
    o.lay(0.0, 0.7, k.thump(84.0, 0.06));
    o.lay(0.0, 0.7, falling(k, "metal", 5, 0.25, 0.8, [0.7, 1.6]).env(|t| 1.0 - (t / 1.7).clamp(0.0, 1.0).powi(2)));
    o
}
/// Eine Mauer stürzt ein
pub fn collapse(k: &mut Kit) -> Buf {
    let mut o = k.still(3.6);
    let rumble = k.noise(3.4).low(170.0);
    o.lay(0.0, 1.0, rumble.env(|t| hit(t, 0.12, 0.75)));
    for (at, hz) in [(0.0, 58.0), (0.35, 48.0), (0.8, 54.0)] {
        o.lay(at, 0.8 - at * 0.4, k.thump(hz, 0.14));
    }
    o.lay(0.0, 0.9, falling(k, "stone", 40, 0.05, 2.4, [0.35, 1.6]));
    o.lay(0.1, 0.45, k.grains(420, 3.0, [500.0, 4500.0], [1.0, 9.0], |u| u.powf(1.5)));
    o.lay(0.2, 0.3, k.noise(3.0).band(1300.0, 0.4).env(|t| hit(t, 0.3, 0.8)));
    o
}
pub fn tear(k: &mut Kit) -> Buf {
    let mut o = k.still(0.55);
    let rough = k.drift(0.5, 160.0);
    let b = k.noise(0.5).sweep(Shape::Bandpass, 0.9, |t| 2200.0 + 5200.0 * t);
    o.lay(0.0, 0.8, crate::kit::times(b, &rough).env(|t| hit(t, 0.02, 0.2)));
    o.lay(0.0, 0.7, k.grains(130, 0.42, [2500.0, 8000.0], [0.5, 2.0], |u| u));
    o
}
pub fn ice(k: &mut Kit) -> Buf {
    let mut o = k.still(1.3);
    // Risse im Eis zwitschern: Hohes kommt vor Tiefem an
    let hz = k.near(3800.0, 0.2);
    o.lay(0.0, 0.5, k.tone(0.25, |t| 500.0 + hz * (-t / 0.02).exp()).env(|t| hit(t, 0.001, 0.045)));
    o.lay(0.0, 0.9, cracks(k, 22, 0.35, [1800.0, 8000.0]));
    o.lay(0.0, 0.5, k.thump(120.0, 0.03));
    o.lay(0.0, 0.8, falling(k, "glass", 18, 0.05, 0.9, [0.5, 1.7]));
    o
}

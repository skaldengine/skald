//! Zauber: Glitzern, Aufladen, Schilde, Sprünge durch den Raum.
use crate::{
    buf::{Buf, bump, hit, hold},
    kit::Kit,
};
use skald_sound::dsp::Shape;

/// Eigentöne einer Glocke
const BELL: &[f32] = &[1.0, 2.0, 2.99, 4.2, 5.4, 6.8];
/// Fünf Töne, die immer zusammenpassen
const FIVE: [f32; 5] = [1.0, 1.122, 1.26, 1.498, 1.682];

/// Viele kleine Glocken zwischen `from` und `from + secs`
fn glitter(k: &mut Kit, n: usize, secs: f32, base: f32, when: impl Fn(f32) -> f32) -> Buf {
    let mut o = k.still(secs);
    for _ in 0..n {
        let at = when(k.rnd(0.0, 1.0)) * secs;
        let (step, up) = (FIVE[k.rnd(0.0, 4.99) as usize], [1.0, 2.0, 4.0][k.rnd(0.0, 2.99) as usize]);
        let g = k.rnd(0.2, 1.0);
        let tick = k.slap(7000.0, 0.6, 0.001);
        o.lay(at, g, k.ring(tick, base * step * up, 0.16, 0.5, BELL));
    }
    o
}
/// Klangfläche aus reinen Tönen, `step(t)` verschiebt alle zugleich
fn choir(k: &mut Kit, secs: f32, base: f32, parts: &[f32], step: impl Fn(f32) -> f32) -> Buf {
    let mut o = k.still(secs);
    for p in parts {
        let off = k.rnd(0.996, 1.004);
        o.lay(0.0, 1.0 / p.sqrt(), k.tone(secs, |t| base * p * off * step(t)));
    }
    o
}
pub fn cast(k: &mut Kit) -> Buf {
    let mut o = k.still(1.3);
    let b = k.noise(0.9).sweep(Shape::Bandpass, 1.6, |t| 500.0 + 4200.0 * bump(t, 0.32, 0.16));
    o.lay(0.0, 0.9, b.env(|t| bump(t, 0.3, 0.15)));
    let base = k.near(392.0, 0.03);
    let up = |t: f32| 1.0 + 0.5 * (t / 0.32).min(1.0).powi(2);
    o.lay(0.0, 0.6, choir(k, 0.9, base, &[1.0, 1.5, 2.0, 3.0], up).env(|t| hit(t, 0.28, 0.14)));
    o.lay(0.22, 0.6, glitter(k, 16, 0.7, base * 2.0, |u| u * u));
    o
}
pub fn impact(k: &mut Kit) -> Buf {
    let mut o = k.still(1.0);
    o.lay(0.0, 0.8, k.thump(80.0, 0.07));
    o.lay(
        0.0,
        0.8,
        k.noise(0.5).sweep(Shape::Lowpass, 0.8, |t| 400.0 + 8000.0 * (-t / 0.05).exp()).env(|t| hit(t, 0.002, 0.07)),
    );
    let base = k.near(587.0, 0.04);
    o.lay(
        0.0,
        0.6,
        choir(k, 0.6, base, &[1.0, 1.414, 2.1, 3.3], |t| 1.0 + (-t / 0.04).exp()).env(|t| hit(t, 0.002, 0.11)),
    );
    o.lay(0.03, 0.4, glitter(k, 12, 0.5, base * 2.0, |u| u * u));
    o
}
pub fn heal(k: &mut Kit) -> Buf {
    let mut o = k.still(2.0);
    let base = k.near(523.0, 0.02);
    o.lay(0.0, 0.7, choir(k, 1.8, base * 0.5, &[1.0, 1.26, 1.498, 2.0, 2.52], |_| 1.0).env(|t| hit(t, 0.35, 0.42)));
    for (i, f) in [1.0f32, 1.26, 1.498, 2.0].iter().enumerate() {
        let tick = k.slap(5000.0, 0.6, 0.002);
        o.lay(0.12 * i as f32, 0.6, k.ring(tick, base * f, 0.32, 0.6, BELL));
    }
    o.lay(0.3, 0.3, glitter(k, 18, 1.0, base * 2.0, |u| u));
    o
}
pub fn shield(k: &mut Kit) -> Buf {
    let mut o = k.still(1.5);
    let base = k.near(196.0, 0.03);
    let hum = choir(k, 1.4, base, &[1.0, 1.5, 2.01, 3.02, 4.5], |t| 0.75 + 0.25 * (t / 0.18).min(1.0));
    o.lay(0.0, 1.0, hum.env(|t| hold(t, 0.09, 0.9, 1.4) * (1.0 + 0.25 * (t * 44.0).sin())));
    o.lay(0.0, 0.4, k.noise(0.6).band(3000.0, 1.2).env(|t| hit(t, 0.06, 0.1)));
    o.lay(0.1, 0.25, glitter(k, 8, 0.6, base * 6.0, |u| u));
    o
}
pub fn teleport(k: &mut Kit) -> Buf {
    let mut o = k.still(1.2);
    // Erst saugt es an, dann ist man weg, dann schließt sich die Luft
    let suck = k.noise(0.5).sweep(Shape::Bandpass, 2.0, |t| 300.0 + 6000.0 * (t / 0.45).powi(3));
    o.lay(0.0, 0.8, suck.env(|t| (t / 0.45).min(1.0).powi(2) * hold(t, 0.01, 0.03, 0.47)));
    let hz = k.near(180.0, 0.05);
    let rise = move |t: f32| hz * (1.0 + 7.0 * (t / 0.45).powi(3));
    o.lay(0.0, 0.5, k.tone(0.46, rise).env(|t| hold(t, 0.1, 0.02, 0.46)));
    o.lay(0.45, 1.0, k.thump(66.0, 0.07));
    o.lay(0.45, 0.6, k.slap(3500.0, 0.4, 0.012));
    o.lay(0.47, 0.4, glitter(k, 14, 0.6, 1050.0, |u| u * u));
    o
}
pub fn frost(k: &mut Kit) -> Buf {
    let mut o = k.still(1.4);
    let b = k.noise(1.2).sweep(Shape::Bandpass, 1.0, |t| 7500.0 - 3200.0 * t);
    o.lay(0.0, 0.6, b.env(|t| hit(t, 0.08, 0.24)));
    o.lay(0.0, 0.8, k.grains(110, 1.0, [2800.0, 11000.0], [0.4, 2.5], |u| u.sqrt()));
    o.lay(0.05, 0.6, glitter(k, 18, 0.9, 1480.0, |u| u));
    o
}
pub fn lightning(k: &mut Kit) -> Buf {
    let mut o = k.still(0.9);
    let mut at = 0.0;
    while at < 0.5 {
        let (d, g) = (k.rnd(0.001, 0.005), k.rnd(0.3, 1.0) * (1.0 - at));
        let hz = k.rnd(2200.0, 6500.0);
        o.lay(at, g, k.slap(hz, 0.4, d));
        at += k.rnd(0.004, 0.035);
    }
    let buzz = k.rough(0.6, 118.0, |_| 118.0).high(700.0).env(|t| hit(t, 0.002, 0.16));
    o.lay(0.0, 0.5, buzz);
    o.lay(0.0, 0.7, k.thump(90.0, 0.05));
    o
}
/// Etwas lädt sich auf
pub fn charge(k: &mut Kit) -> Buf {
    let d = 1.4;
    let mut o = k.still(d);
    let hz = k.near(90.0, 0.05);
    let rise = move |t: f32| hz * (1.0 + 5.0 * (t / d).powi(2));
    let hum = k.rough(d, 220.0, rise).low(2400.0);
    o.lay(0.0, 0.8, hum.env(move |t| (0.55 + 0.45 * (t * t * 95.0).sin()) * (0.15 + 0.85 * t / d)));
    o.lay(0.0, 0.4, k.noise(d).sweep(Shape::Bandpass, 3.0, move |t| 8.0 * rise(t)).env(move |t| (t / d).powi(2)));
    o.env(move |t| hold(t, 0.05, 0.03, d))
}

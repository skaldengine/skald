//! Oberfläche und Belohnung: kurze Töne, die man sofort versteht. Hoch und steigend heißt ja, tief und fallend nein.
use crate::{
    buf::{Buf, bump, hit, hold, sine},
    kit::Kit,
};
use skald_sound::dsp::Shape;

/// Gezupfter Ton mit etwas Holz davor
fn note(k: &mut Kit, hz: f32, d: f32) -> Buf {
    let mut o = k.still(d * 5.0);
    for (n, g, f) in [(1.0, 1.0, 1.0), (2.0, 0.32, 0.6), (3.0, 0.14, 0.45), (5.4, 0.06, 0.25)] {
        o.lay(0.0, g, k.tone(d * 5.0, move |_| hz * n).env(move |t| hit(t, 0.002, d * f)));
    }
    o.lay(0.0, 0.12 + 0.25 * k.hard, k.slap(hz * 4.0, 1.0, 0.003));
    o
}
/// Mehrere Töne nacheinander: `[Beginn, Hz, Dauer, Stärke]`
fn tune(k: &mut Kit, notes: &[[f32; 4]]) -> Buf {
    // Eine Verstimmung für alle, sonst klingt es falsch
    let mut o = k.still(0.05);
    let off = k.rnd(0.985, 1.015);
    for n in notes {
        o.lay(n[0], n[3], note(k, n[1] * off, n[2]));
    }
    o
}
pub fn click(k: &mut Kit) -> Buf {
    let mut o = k.still(0.07);
    let hz = k.near(1900.0, 0.04);
    o.lay(0.0, 1.0, k.slap(hz, 1.6, 0.004));
    o.lay(0.0, 0.7, k.tone(0.05, move |t| hz * 0.45 * (1.0 + (-t / 0.004).exp())).env(|t| hit(t, 0.0006, 0.008)));
    o
}
pub fn hover(k: &mut Kit) -> Buf {
    let hz = k.near(1250.0, 0.03);
    k.tone(0.09, move |_| hz).env(|t| hit(t, 0.004, 0.014))
}
pub fn back(k: &mut Kit) -> Buf {
    tune(k, &[[0.0, 660.0, 0.03, 0.8], [0.055, 494.0, 0.05, 1.0]])
}
pub fn confirm(k: &mut Kit) -> Buf {
    tune(k, &[[0.0, 660.0, 0.04, 0.8], [0.075, 988.0, 0.11, 1.0]])
}
pub fn error(k: &mut Kit) -> Buf {
    let mut o = k.still(0.45);
    let off = k.rnd(0.98, 1.02);
    for (at, hz, g) in [(0.0, 208.0, 0.9), (0.14, 185.0, 1.0)] {
        for f in [1.0, 1.06] {
            let hz = hz * f * off;
            o.lay(at, g * 0.6, k.rough(0.13, hz, move |_| hz).low(1500.0).env(|t| hold(t, 0.006, 0.05, 0.13)));
        }
    }
    o
}
pub fn warning(k: &mut Kit) -> Buf {
    let mut o = k.still(0.9);
    let off = k.rnd(0.99, 1.01);
    for i in 0..3 {
        let hz = 880.0 * off;
        let beep = k.wave(0.16, move |_| hz, |p| sine(p) + 0.35 * sine((3.0 * p).fract()));
        o.lay(0.28 * i as f32, 1.0, beep.env(|t| hold(t, 0.006, 0.03, 0.16)));
    }
    o
}
pub fn reward(k: &mut Kit) -> Buf {
    let mut o = tune(
        k,
        &[[0.0, 523.0, 0.12, 0.7], [0.09, 659.0, 0.12, 0.75], [0.18, 784.0, 0.14, 0.8], [0.27, 1047.0, 0.32, 1.0]],
    );
    o.lay(0.27, 0.15, k.grains(50, 0.7, [5000.0, 12000.0], [1.0, 5.0], |u| u * u));
    o
}
pub fn levelup(k: &mut Kit) -> Buf {
    let mut o = reward(k);
    for (hz, g) in [(523.0, 0.5), (659.0, 0.4), (784.0, 0.4), (1047.0, 0.3), (1568.0, 0.2)] {
        o.lay(0.42, g, note(k, hz, 0.45));
        let swell = k.rough(1.3, hz, move |_| hz * 0.5).low(2200.0);
        o.lay(0.42, 0.25 * g, swell.env(|t| hold(t, 0.06, 1.0, 1.3)));
    }
    o
}
pub fn coin(k: &mut Kit) -> Buf {
    let mut o = k.still(0.6);
    let base = k.near(2350.0, 0.03);
    for (at, f, g) in [(0.0, 1.0, 0.6), (0.07, 1.335, 1.0)] {
        let tick = k.slap(8000.0, 0.6, 0.001);
        o.lay(at, g, k.ring(tick, base * f, 0.13, 0.4, &[1.0, 1.51, 2.42, 3.3]));
        o.lay(at, 0.5 * g, k.tone(0.4, move |_| base * f * 0.5).env(|t| hit(t, 0.002, 0.08)));
    }
    o
}
pub fn pickup(k: &mut Kit) -> Buf {
    let mut o = k.still(0.3);
    let hz = k.near(480.0, 0.04);
    o.lay(0.0, 1.0, k.tone(0.2, move |t| hz * (1.0 + 6.0 * t)).env(|t| hit(t, 0.006, 0.05)));
    o.lay(0.0, 0.35, k.flow("cloth", [0.8, 1.2, 0.6, 0.5], 0.2).env(|t| hit(t, 0.01, 0.04)));
    o
}
pub fn tick(k: &mut Kit) -> Buf {
    let mut o = k.still(0.06);
    o.lay(0.0, 1.0, k.slap(2800.0, 2.2, 0.003));
    o.lay(0.0, 0.5, k.strike("wood", 0.3, 2.6, 0.0, 0.9).env(|t| (-t / 0.012).exp()));
    o
}
/// Fenster oder Tasche geht auf
pub fn open(k: &mut Kit) -> Buf {
    let mut o = k.still(0.35);
    let b = k.noise(0.3).sweep(Shape::Bandpass, 1.2, |t| 700.0 + 9000.0 * t);
    o.lay(0.0, 1.0, b.env(|t| bump(t, 0.09, 0.055)));
    o.lay(0.06, 0.5, note(k, 784.0, 0.05));
    o
}
pub fn close(k: &mut Kit) -> Buf {
    let mut o = k.still(0.35);
    let b = k.noise(0.3).sweep(Shape::Bandpass, 1.2, |t| 3300.0 * (-t * 9.0).exp() + 350.0);
    o.lay(0.0, 1.0, b.env(|t| bump(t, 0.07, 0.05)));
    o.lay(0.09, 0.6, note(k, 392.0, 0.04));
    o
}
pub fn page(k: &mut Kit) -> Buf {
    let mut o = k.still(0.5);
    let b = k.noise(0.4).sweep(Shape::Bandpass, 0.8, |t| 2500.0 + 5000.0 * bump(t, 0.17, 0.1));
    o.lay(0.0, 0.8, b.env(|t| bump(t, 0.16, 0.09)));
    o.lay(0.0, 0.6, k.grains(45, 0.38, [2500.0, 9000.0], [0.6, 3.0], |u| u));
    o.lay(0.3, 0.4, k.slap(1500.0, 0.7, 0.008));
    o
}
pub fn win(k: &mut Kit) -> Buf {
    fanfare(k, &[(0.0, 392.0, 0.13), (0.15, 523.0, 0.13), (0.30, 659.0, 0.13), (0.45, 784.0, 0.9)], 1.5)
}
pub fn lose(k: &mut Kit) -> Buf {
    fanfare(k, &[(0.0, 392.0, 0.24), (0.28, 370.0, 0.24), (0.56, 349.0, 0.24), (0.84, 262.0, 0.9)], 1.19)
}
/// Blech: Der Klang wird mit der Kraft heller. `third`: Abstand der zweiten Stimme
fn fanfare(k: &mut Kit, notes: &[(f32, f32, f32)], third: f32) -> Buf {
    let mut o = k.still(1.8);
    for (at, hz, d) in notes.iter().copied() {
        for (f, g) in [(1.0, 1.0), (third, 0.55), (0.5, 0.5)] {
            let hz = hz * f * k.rnd(0.997, 1.003);
            let v = k.rough(d + 0.15, hz, move |t| hz * (1.0 + 0.004 * (t * 33.0).sin() * (t * 3.0).min(1.0)));
            let v = v.sweep(Shape::Lowpass, 0.8, move |t| hz * (1.5 + 5.0 * hit(t, 0.04, d)));
            o.lay(at, g, v.env(move |t| hold(t, 0.025, 0.14, d + 0.15)));
        }
    }
    o
}
pub fn heart(k: &mut Kit) -> Buf {
    // Zwei Schläge, dann Ruhe: endlos im Takt
    let mut o = k.still(k.all());
    let beats = (k.secs / 0.95).round().max(1.0);
    for i in 0..beats as usize {
        let at = i as f32 * k.secs / beats;
        for (d, hz, g) in [(0.0, 52.0, 1.0), (0.27, 64.0, 0.65)] {
            let b = k.thump(hz, 0.05).low(220.0);
            k.event(&mut o, at + d, g, b);
        }
    }
    o
}
pub fn drink(k: &mut Kit) -> Buf {
    let mut o = k.still(1.1);
    for i in 0..3 {
        let (at, hz) = (0.32 * i as f32, k.rnd(230.0, 330.0));
        o.lay(at, 1.0, k.tone(0.14, move |t| hz * (1.0 + 7.0 * t)).env(|t| bump(t, 0.045, 0.028)));
        o.lay(at + 0.05, 0.4, k.bubbles(6, 0.12, [400.0, 1300.0], |u| u));
    }
    o
}
/// Uhr, die läuft
pub fn clock(k: &mut Kit) -> Buf {
    let mut o = k.still(k.all());
    let beats = (k.secs / 0.5).round().max(1.0) as usize;
    for i in 0..beats {
        let hz = if i % 2 == 0 { 3000.0 } else { 2300.0 };
        let mut b = k.slap(hz, 2.5, 0.003);
        b.lay(0.0, 0.4, k.strike("wood", 0.3, 2.2, 0.0, 0.8).env(|t| (-t / 0.012).exp()));
        k.event(&mut o, i as f32 * k.secs / beats as f32, 1.0, b);
    }
    o
}

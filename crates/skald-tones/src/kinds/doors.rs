//! Türen, Truhen, Schlösser, Hebel, dazu Fässer und Kisten, die man schiebt.
use crate::{
    buf::{Buf, bump, hit, hold},
    kit::{Kit, times},
};

/// Knarren: Die Angel ruckt, jeder Ruck regt das Holz an. `hz` Rucke je Sekunde am Anfang und am Ende
fn creak(k: &mut Kit, secs: f32, hz: [f32; 2], body: f32) -> Buf {
    let mut o = k.still(secs);
    let mut t = 0.0;
    while t < secs * 0.96 {
        let u = t / secs;
        let g = k.rnd(0.5, 1.0) * bump(u, 0.45, 0.42);
        o.lay(t, g, k.noise(0.004).env(|t| hit(t, 0.0003, 0.0008)));
        let rate = hz[0] + (hz[1] - hz[0]) * u + 0.25 * hz[0] * (u * 9.0).sin();
        t += k.near(1.0 / rate.max(12.0), 0.12);
    }
    k.ring(o, body, 0.014, 0.4, &[1.0, 1.58, 2.24, 3.1, 4.3, 5.9])
}
/// Falle des Schlosses: zwei Klicke
fn latch(k: &mut Kit, o: &mut Buf, at: f32, gain: f32) {
    for (d, hz, g) in [(0.0, 2300.0, 0.7), (0.045, 1500.0, 1.0)] {
        o.lay(at + d, g * gain, k.slap(hz, 0.9, 0.005));
        o.lay(at + d, 0.4 * g * gain, k.strike("metal", 0.4, 1.6, 0.0, 0.6).env(|t| (-t / 0.025).exp()));
    }
}
pub fn open(k: &mut Kit) -> Buf {
    let mut o = k.still(1.5);
    latch(k, &mut o, 0.0, 0.8);
    let from = k.near(65.0, 0.15);
    o.lay(0.16, 0.75, creak(k, 1.1, [from, from * 1.9], 430.0));
    o.lay(0.14, 0.2, k.noise(1.2).band(420.0, 0.6).env(|t| bump(t, 0.5, 0.35)));
    o
}
pub fn close(k: &mut Kit) -> Buf {
    let mut o = k.still(1.0);
    let from = k.near(100.0, 0.15);
    o.lay(0.0, 0.35, creak(k, 0.34, [from, from * 0.6], 470.0));
    o.lay(0.36, 1.0, k.strike("wood", 1.0, 0.42, 0.5, 0.4));
    o.lay(0.36, 0.9, k.thump(82.0, 0.05));
    latch(k, &mut o, 0.37, 0.5);
    o
}
/// Stahltür: Riegel, dann fällt sie ins Schloss
pub fn metal(k: &mut Kit) -> Buf {
    let mut o = k.still(1.8);
    o.lay(0.0, 0.35, k.noise(0.3).band(1500.0, 1.0).env(|t| bump(t, 0.14, 0.09)));
    o.lay(0.3, 1.0, k.strike("metal", 1.0, 0.36, 0.0, 0.6).env(|t| (-t / 0.35).exp()));
    o.lay(0.3, 0.9, k.thump(62.0, 0.09));
    o.lay(0.3, 0.5, k.slap(1900.0, 0.5, 0.010));
    latch(k, &mut o, 0.46, 0.6);
    o
}
/// Schiebetür mit Motor
pub fn slide(k: &mut Kit) -> Buf {
    let mut o = k.still(1.0);
    let hz = k.near(150.0, 0.08);
    let spin = move |t: f32| hz * (0.4 + 0.6 * hold(t, 0.15, 0.2, 0.8));
    o.lay(0.0, 0.45, k.rough(0.8, 150.0, spin).band(900.0, 0.7).env(|t| hold(t, 0.04, 0.12, 0.8)));
    o.lay(0.0, 0.9, k.noise(0.8).band(2400.0, 0.7).env(|t| hold(t, 0.12, 0.25, 0.8)));
    o.lay(0.78, 0.9, k.thump(92.0, 0.035));
    o.lay(0.78, 0.5, k.slap(2200.0, 0.8, 0.008));
    o
}
/// Steinernes Tor, das über den Boden schleift
pub fn gate(k: &mut Kit) -> Buf {
    let mut o = k.still(3.4);
    let jerk = k.drift(2.9, 16.0);
    let grind = k.noise(2.9).low(420.0);
    o.lay(0.0, 1.0, times(grind, &jerk).env(|t| hold(t, 0.25, 0.3, 2.9)));
    let jerk = k.drift(2.9, 28.0);
    o.lay(0.0, 0.4, times(k.noise(2.9).band(1500.0, 0.6), &jerk).env(|t| hold(t, 0.3, 0.3, 2.9)));
    o.lay(0.05, 0.3, k.grains(200, 2.8, [500.0, 3500.0], [1.0, 7.0], |u| u));
    o.lay(2.85, 1.0, k.thump(48.0, 0.16));
    o.lay(2.85, 0.6, k.strike("stone", 1.0, 0.4, 0.7, 0.5));
    o
}
pub fn chest(k: &mut Kit) -> Buf {
    let mut o = k.still(1.3);
    latch(k, &mut o, 0.0, 1.0);
    let from = k.near(110.0, 0.15);
    o.lay(0.2, 0.7, creak(k, 0.55, [from, from * 1.5], 620.0));
    o.lay(0.8, 0.8, k.strike("wood", 0.7, 0.8, 0.4, 0.4));
    o.lay(0.8, 0.4, k.thump(120.0, 0.03));
    o
}
/// Schlüssel dreht sich, der Riegel springt
pub fn lock(k: &mut Kit) -> Buf {
    let mut o = k.still(0.75);
    for i in 0..5 {
        let (at, hz) = (k.near(0.055 * i as f32, 0.15), k.rnd(3200.0, 5200.0));
        o.lay(at, 0.3, k.slap(hz, 1.2, 0.003));
    }
    latch(k, &mut o, 0.38, 1.0);
    o.lay(0.42, 0.45, k.thump(190.0, 0.015));
    o
}
pub fn lever(k: &mut Kit) -> Buf {
    let mut o = k.still(0.9);
    let from = k.near(75.0, 0.1);
    o.lay(0.0, 0.5, creak(k, 0.3, [from, from * 1.6], 540.0));
    o.lay(0.32, 1.0, k.strike("metal", 0.8, 0.62, 0.0, 0.5).env(|t| (-t / 0.12).exp()));
    o.lay(0.32, 0.7, k.thump(105.0, 0.035));
    o.lay(0.33, 0.5, k.slap(1800.0, 0.8, 0.007));
    o
}
/// Etwas Schweres wird geschoben: endlos
pub fn drag(k: &mut Kit) -> Buf {
    let secs = k.all();
    let jerk = k.drift(secs, 11.0);
    let mut o = k.still(secs);
    o.lay(0.0, 1.0, times(k.noise(secs).band(330.0, 0.5), &jerk));
    let jerk = k.drift(secs, 23.0);
    o.lay(0.0, 0.35, times(k.noise(secs).band(1700.0, 0.5), &jerk));
    o
}

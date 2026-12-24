//! Explosionen und Schüsse. Ein Knall ist eine Druckwelle (steil, dann Sog), Luft, die nachströmt, und Grollen.
use crate::{
    buf::{Buf, bump, hit},
    kit::Kit,
};
use skald_sound::dsp::Shape;

/// Druckwelle: `ms` lang drückt sie, danach saugt sie
fn wave(k: &mut Kit, ms: f32) -> Buf {
    let d = k.near(ms, 0.1) * 0.001;
    let mut o = k.still(d * 8.0);
    let n = o.x.len() as f32;
    o.x.iter_mut().enumerate().for_each(|(i, x)| {
        let t = i as f32 / n * 8.0;
        // Der Anstieg dauert eine Viertelmillisekunde
        *x = (1.0 - t) * (-0.9 * t).exp() * (i as f32 / 12.0).min(1.0);
    });
    o
}
/// Rauschen, das mit der Zeit dumpfer wird
fn burn(k: &mut Kit, secs: f32, from: f32, to: f32, fall: f32) -> Buf {
    k.noise(secs * 5.0)
        .sweep(Shape::Lowpass, 0.6, move |t| to + (from - to) * (-t / fall).exp())
        .env(move |t| hit(t, 0.0015, secs))
}
fn debris(k: &mut Kit, n: usize, secs: f32) -> Buf {
    k.grains(n, secs, [500.0, 5000.0], [1.0, 8.0], |u| 0.08 + 0.92 * u * u)
}
pub fn explosion(k: &mut Kit) -> Buf {
    let mut o = k.still(3.2);
    o.lay(0.0, 1.0, wave(k, 9.0));
    o.lay(0.0, 1.0, burn(k, 0.42, 6500.0, 170.0, 0.16).drive(1.8));
    o.lay(0.0, 0.8, k.tone(1.4, |t| 38.0 + 60.0 * (-t / 0.09).exp()).env(|t| hit(t, 0.004, 0.32)));
    o.lay(0.03, 0.5, burn(k, 0.8, 900.0, 90.0, 0.5));
    o.lay(0.15, 0.22, debris(k, 160, 2.4));
    o
}
pub fn small(k: &mut Kit) -> Buf {
    let mut o = k.still(1.3);
    o.lay(0.0, 1.0, wave(k, 4.0));
    o.lay(0.0, 0.95, burn(k, 0.16, 8000.0, 300.0, 0.07).drive(1.8));
    o.lay(0.0, 0.7, k.tone(0.6, |t| 55.0 + 90.0 * (-t / 0.05).exp()).env(|t| hit(t, 0.003, 0.13)));
    o.lay(0.06, 0.25, debris(k, 60, 0.9));
    o
}
/// Weit weg bleibt nur das Tiefe, und es rollt
pub fn far(k: &mut Kit) -> Buf {
    let mut o = k.still(4.0);
    let roll = k.drift(3.8, 7.0);
    let b = k.noise(3.8).low(210.0).low(400.0);
    o.lay(0.0, 1.0, crate::kit::times(b, &roll).env(|t| hit(t, 0.05, 0.85)));
    o.lay(0.0, 0.8, k.thump(44.0, 0.2));
    o
}
pub fn fireball(k: &mut Kit) -> Buf {
    let mut o = k.still(1.8);
    let b = k.noise(1.7).sweep(Shape::Bandpass, 0.7, |t| 240.0 + 1500.0 * bump(t, 0.22, 0.2));
    o.lay(0.0, 1.0, b.env(|t| hit(t, 0.12, 0.34)));
    o.lay(0.03, 0.7, k.noise(1.5).low(190.0).env(|t| hit(t, 0.09, 0.3)));
    o.lay(0.15, 0.2, k.grains(70, 1.4, [1500.0, 6000.0], [0.8, 4.0], |u| u));
    o
}
pub fn thunder(k: &mut Kit) -> Buf {
    let mut o = k.still(7.5);
    for i in 0..7 {
        let (at, g) = (k.rnd(0.0, 0.5), 1.0 - 0.1 * i as f32);
        let ms = k.rnd(4.0, 14.0);
        o.lay(at, 0.6 * g, wave(k, ms));
        o.lay(at, 0.7 * g, burn(k, 0.12, 5500.0, 400.0, 0.06));
    }
    let roll = k.drift(7.2, 3.2);
    let b = k.noise(7.2).low(150.0).low(420.0);
    o.lay(0.1, 1.0, crate::kit::times(b, &roll).env(|t| hit(t, 0.25, 1.9)));
    o
}
/// Schuss: `ms` Druckwelle, `crack` heller Anteil, `body` Hz des Tiefen, `tail` Sekunden Nachhall der Umgebung
fn shot(k: &mut Kit, ms: f32, crack: f32, body: f32, burst: f32, tail: f32) -> Buf {
    let mut o = k.still(tail * 5.0);
    o.lay(0.0, 1.0, wave(k, ms));
    o.lay(0.0, 0.9 * crack, k.slap(5200.0, 0.35, 0.008));
    o.lay(0.0, 0.95, burn(k, burst, 9500.0, 420.0, burst * 0.5).drive(2.2));
    o.lay(0.0, 0.75, k.tone(0.5, |t| body * (1.0 + 1.6 * (-t / 0.02).exp())).env(|t| hit(t, 0.001, burst * 1.3)));
    // Was die Umgebung zurückwirft
    o.lay(0.02, 0.16, burn(k, tail, 3200.0, 350.0, tail * 0.6));
    o
}
pub fn pistol(k: &mut Kit) -> Buf {
    shot(k, 1.3, 0.8, 140.0, 0.038, 0.14)
}
pub fn rifle(k: &mut Kit) -> Buf {
    shot(k, 1.7, 1.0, 105.0, 0.055, 0.24)
}
pub fn shotgun(k: &mut Kit) -> Buf {
    shot(k, 3.0, 0.6, 72.0, 0.095, 0.26)
}
pub fn sniper(k: &mut Kit) -> Buf {
    let mut o = shot(k, 2.2, 1.0, 82.0, 0.085, 0.55);
    o.lay(0.16, 0.18, burn(k, 0.4, 1500.0, 250.0, 0.3));
    o
}
pub fn cannon(k: &mut Kit) -> Buf {
    let mut o = shot(k, 7.0, 0.4, 46.0, 0.24, 0.6);
    o.lay(0.0, 0.7, k.noise(1.6).low(130.0).env(|t| hit(t, 0.01, 0.35)));
    o
}
pub fn silenced(k: &mut Kit) -> Buf {
    let mut o = k.still(0.35);
    o.lay(0.0, 1.0, k.noise(0.3).sweep(Shape::Bandpass, 0.7, |t| 1900.0 - 3500.0 * t).env(|t| hit(t, 0.002, 0.03)));
    o.lay(0.0, 0.5, k.thump(150.0, 0.02));
    o.lay(0.035, 0.35, k.slap(3800.0, 1.2, 0.004));
    o.lay(0.07, 0.25, k.slap(2900.0, 1.2, 0.004));
    o
}
pub fn laser(k: &mut Kit) -> Buf {
    let (mut o, hz) = (k.still(0.4), k.near(1900.0, 0.08));
    let fall = move |t: f32| 170.0 + hz * (-t / 0.055).exp();
    o.lay(0.0, 1.0, k.rough(0.36, 900.0, fall).low(6000.0).env(|t| hit(t, 0.002, 0.075)));
    o.lay(0.0, 0.6, k.tone(0.36, move |t| 2.01 * fall(t)).env(|t| hit(t, 0.002, 0.05)));
    o.lay(0.0, 0.3, k.slap(4000.0, 0.5, 0.006));
    o
}
pub fn plasma(k: &mut Kit) -> Buf {
    let (mut o, hz) = (k.still(0.7), k.near(420.0, 0.08));
    let fall = move |t: f32| 70.0 + hz * (-t / 0.10).exp();
    let hum = k.rough(0.65, 300.0, move |t| fall(t) * (1.0 + 0.12 * (t * 190.0).sin()));
    o.lay(0.0, 1.0, hum.low(2600.0).drive(1.6).env(|t| hit(t, 0.006, 0.14)));
    o.lay(0.0, 0.5, k.noise(0.5).sweep(Shape::Bandpass, 2.5, move |t| 5.0 * fall(t)).env(|t| hit(t, 0.004, 0.11)));
    o
}
/// Magazin raus, rein, Verschluss
pub fn reload(k: &mut Kit) -> Buf {
    let mut o = k.still(1.25);
    for (at, hz, g) in [(0.0, 2600.0, 0.6), (0.09, 1700.0, 0.4), (0.55, 1500.0, 0.8), (0.58, 3100.0, 0.7)] {
        o.lay(at, g, k.slap(hz, 0.9, 0.006));
        let tone = hz / 1400.0;
        o.lay(at, g * 0.5, k.strike("metal", 0.5, tone, 0.0, 0.7).env(|t| (-t / 0.03).exp()));
    }
    o.lay(0.88, 0.35, k.noise(0.12).band(3400.0, 1.4).env(|t| bump(t, 0.05, 0.03)));
    for (at, hz) in [(0.95, 2100.0), (1.02, 3300.0)] {
        o.lay(at, 1.0, k.slap(hz, 0.7, 0.007));
        o.lay(at, 0.5, k.strike("metal", 0.7, hz / 1500.0, 0.0, 0.9).env(|t| (-t / 0.04).exp()));
    }
    o
}
pub fn dry(k: &mut Kit) -> Buf {
    let mut o = k.still(0.12);
    o.lay(0.0, 0.5, k.slap(3600.0, 1.1, 0.002));
    o.lay(0.022, 1.0, k.slap(2400.0, 1.0, 0.004));
    o.lay(0.022, 0.4, k.strike("metal", 0.4, 2.0, 0.0, 0.8).env(|t| (-t / 0.015).exp()));
    o
}
/// Hülse fällt auf harten Boden
pub fn shell(k: &mut Kit) -> Buf {
    let mut o = k.still(0.75);
    let (mut at, mut gap, mut g, base) = (0.0, k.near(0.17, 0.2), 1.0, k.near(4300.0, 0.08));
    while gap > 0.012 {
        let tick = k.slap(7000.0, 0.6, 0.001);
        o.lay(at, g, k.ring(tick, base, 0.045, 0.6, &[1.0, 1.52, 2.31, 2.9]));
        (at, gap, g) = (at + gap, gap * 0.62, g * 0.66);
    }
    o
}
pub fn ricochet(k: &mut Kit) -> Buf {
    let (mut o, hz) = (k.still(0.7), k.near(3100.0, 0.15));
    o.lay(0.0, 0.8, k.slap(4500.0, 0.5, 0.004));
    o.lay(0.0, 0.5, k.strike("stone", 0.8, 1.8, 0.3, 1.0));
    let whine = k.tone(0.6, move |t| hz * (1.0 - 0.55 * t / 0.6) * (1.0 + 0.03 * (t * 210.0).sin()));
    o.lay(0.004, 0.7, whine.env(|t| hit(t, 0.015, 0.15)));
    o.lay(
        0.004,
        0.3,
        k.noise(0.4).sweep(Shape::Bandpass, 5.0, move |t| hz * (1.0 - 0.9 * t)).env(|t| hit(t, 0.02, 0.1)),
    );
    o
}
pub fn flyby(k: &mut Kit) -> Buf {
    let mut o = k.still(0.3);
    o.lay(0.045, 0.8, k.slap(5200.0, 0.4, 0.003));
    let b = k.noise(0.28).sweep(Shape::Bandpass, 2.0, |t| 1500.0 + 4500.0 / (1.0 + (t / 0.06).powi(2)));
    o.lay(0.0, 1.0, b.env(|t| bump(t, 0.055, 0.035) + 0.3 * hit((t - 0.05).max(0.0), 0.01, 0.05)));
    o
}

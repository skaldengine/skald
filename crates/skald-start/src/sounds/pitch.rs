//! Klänge vom Bolzplatz: Ball, Pfosten, Pfeife und Leute am Rand.
use super::{Low, TAU, Tone, lap, make, noise};

/// Fuß trifft Leder: dumpf, mit einem kurzen Klatschen davor
pub fn ball() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.24, |t, i| {
        let thump = a.run(150.0 * (-t * 22.0).exp() + 72.0) * (-t * 24.0).exp();
        (0.9 * thump + 0.7 * l.run(noise(i, 31), 2600.0) * (-t * 70.0).exp()).tanh()
    })
}
/// Rohr aus Eisen, das lange nachklingt
pub fn post() -> Vec<f32> {
    let mut l = Low(0.0);
    make(1.2, |t, i| {
        let s = |hz: f32, fade: f32| (t * hz * TAU).sin() * (-t * fade).exp();
        let clang = 0.34 * s(412.0, 5.0) + 0.26 * s(1118.0, 8.0) + 0.16 * s(2140.0, 13.0);
        clang + 0.5 * l.run(noise(i, 32), 3000.0) * s(90.0, 40.0)
    })
}
/// Zwei kurze Pfiffe mit rollender Kugel
pub fn whistle() -> Vec<f32> {
    let (mut a, mut b, mut l) = (Tone(0.0), Tone(0.0), Low(0.0));
    make(0.75, |t, i| {
        let blow = |from: f32, to: f32| ((t - from) * 70.0).clamp(0.0, 1.0) * ((to - t) * 40.0).clamp(0.0, 1.0);
        let pea = 0.62 + 0.38 * (t * 41.0 * TAU).sin();
        let air = l.run(noise(i, 33), 5200.0);
        let on = blow(0.0, 0.17) + blow(0.25, 0.72);
        on * (pea * (0.24 * a.run(2790.0) + 0.17 * b.run(2915.0)) + 0.10 * air)
    })
}
/// Gemurmel von vielen. Schleife
pub fn crowd() -> Vec<f32> {
    let (mut l, mut b, mut c) = (Low(0.0), Low(0.0), Low(0.0));
    lap(8.0, |t, i| {
        let w = |k: f32, p: f32| (t * TAU / 8.0 * k + p).sin();
        let swell = 0.62 + 0.2 * w(1.0, 0.4) + 0.12 * w(3.0, 2.0) + 0.06 * w(11.0, 1.0);
        let x = noise(i, 34);
        // Zwei Bereiche der Stimme: Grundton und Vokal
        let low = l.run(x, 520.0) - b.run(x, 170.0);
        ((1.5 * low + 0.35 * (c.run(x, 1500.0) - low)) * swell).tanh()
    })
}
/// Jubel nach einem Tor
pub fn cheer() -> Vec<f32> {
    let (mut l, mut b, mut c) = (Low(0.0), Low(0.0), Low(0.0));
    make(3.2, |t, i| {
        let env = (t * 5.0).min(1.0) * (-(t - 0.7).max(0.0) * 1.3).exp();
        let x = noise(i, 35);
        let open = 900.0 + 700.0 * (t * 3.0).min(1.0);
        let voice = l.run(x, open) - b.run(x, 330.0);
        let shout = 0.8 + 0.2 * (t * 7.3 * TAU).sin() * (t * 2.1 * TAU).sin();
        0.9 * env * (shout * (2.0 * voice + 0.25 * c.run(x, 4200.0))).tanh()
    })
}

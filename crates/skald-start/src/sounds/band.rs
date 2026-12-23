//! Instrumente für Spiele im Takt. Gestimmt sind sie auf A, andere Töne macht `pitch`: skald/beat.
use super::{Low, TAU, Tone, make, noise};

/// Glockenspiel, A4 = 440 Hz
pub fn chime() -> Vec<f32> {
    make(1.5, |t, _| {
        let part = |k: f32, loud: f32, fade: f32| (t * 440.0 * k * TAU).sin() * loud * (-t * fade).exp();
        let bar = part(1.0, 1.0, 3.2) + part(2.0, 0.30, 5.0) + part(3.93, 0.34, 11.0) + part(9.2, 0.10, 30.0);
        // Ein leichtes Schweben macht es weicher
        0.30 * (bar + 0.35 * part(1.004, 1.0, 2.6)) * (t * 1200.0).min(1.0)
    })
}
/// Gezupfter Bass, A2 = 110 Hz
pub fn bass() -> Vec<f32> {
    let (mut a, mut b, mut l) = (Tone(0.0), Tone(0.0), Low(0.0));
    make(0.9, |t, _| {
        let saw = (1..6).map(|k| (a.0 * k as f32 * TAU).sin() / k as f32).sum::<f32>();
        a.run(110.0);
        let body = l.run(saw, 220.0 + 1500.0 * (-t * 14.0).exp());
        0.42 * (body + 0.6 * b.run(55.0)) * (-t * 3.4).exp() * (t * 500.0).min(1.0)
    })
}
pub fn kick() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.32, |t, i| {
        let skin = a.run(47.0 + 120.0 * (-t * 34.0).exp());
        (1.1 * skin * (-t * 11.0).exp() + 0.5 * l.run(noise(i, 21), 3500.0) * (-t * 160.0).exp()).tanh() * 0.8
    })
}
pub fn snare() -> Vec<f32> {
    let (mut l, mut b) = (Low(0.0), Low(0.0));
    make(0.26, |t, i| {
        let x = l.run(noise(i, 22), 7000.0);
        let wires = (x - b.run(x, 900.0)) * (-t * 19.0).exp();
        let skin = ((t * 186.0 * TAU).sin() + 0.6 * (t * 331.0 * TAU).sin()) * (-t * 30.0).exp();
        0.62 * wires + 0.30 * skin
    })
}
pub fn hat() -> Vec<f32> {
    let mut b = Low(0.0);
    make(0.09, |t, i| {
        let x = noise(i, 23);
        0.34 * (x - b.run(x, 6500.0)) * (-t * 62.0).exp()
    })
}

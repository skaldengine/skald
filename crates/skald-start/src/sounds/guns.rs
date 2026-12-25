use super::{Low, TAU, Tone, make, noise};

fn bang(secs: f32, seed: u32, hz: f32, fade: f32, low: f32) -> Vec<f32> {
    let (mut a, mut l, mut r) = (Tone(0.0), Low(0.0), Low(0.0));
    make(secs, |t, i| {
        let crack = l.run(noise(i, seed), hz * (-t * fade).exp() + 240.0) * (-t * fade).exp();
        let thump = a.run(low * (-t * 24.0).exp() + low * 0.28) * (-t * fade * 1.2).exp();
        let tail = r.run(noise(i, seed + 40), 900.0) * (t * 40.0).min(1.0) * (-t * 7.0).exp();
        (1.5 * crack + 0.8 * thump + 0.35 * tail).tanh() * 0.85
    })
}
pub fn repeater() -> Vec<f32> {
    bang(0.26, 31, 7600.0, 24.0, 210.0)
}
pub fn scatter() -> Vec<f32> {
    bang(0.80, 32, 5200.0, 9.0, 120.0)
}
pub fn longshot() -> Vec<f32> {
    bang(1.10, 33, 12_000.0, 11.0, 150.0)
}
pub fn reload() -> Vec<f32> {
    let mut l = Low(0.0);
    make(1.5, |t, i| {
        let k = |a: f32, fade: f32| if t > a { (-(t - a) * fade).exp() } else { 0.0 };
        let scrape = k(0.95, 16.0) * (1.0 - k(0.95, 60.0));
        let body = (t * 980.0 * TAU).sin() * 0.25 + (t * 310.0 * TAU).sin() * 0.45;
        let n = l.run(noise(i, 34), 4600.0);
        0.7 * (0.6 * k(0.10, 120.0) + k(0.62, 90.0) + 0.8 * k(1.16, 110.0)) * (body + 0.7 * n) + 0.5 * scrape * n
    })
}

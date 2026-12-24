//! Alle Klänge gleich laut, keiner übersteuert, jede Schleife ohne Naht.
use crate::buf::HZ;
use skald_sound::{RATE, db, dsp::Loudness, gain};
use std::f32::consts::FRAC_PI_2;

/// Gemeinsame Lautheit in LUFS: bei Schleifen und Musik über alles, bei einzelnen Klängen die lautesten 0,4 s
pub const LOUD: f32 = -20.0;
/// Höchste Spitze in dB
pub const PEAK: f32 = -1.5;
/// So viel dB darf die Bremse höchstens wegnehmen. Kürzestes bleibt lieber leiser, als dass es platt klingt
const MOST: f32 = 7.0;

/// Ein Eintrag je Kanal
pub type Sides = Vec<Vec<f32>>;

/// Lautheit in LUFS
pub fn loudness(x: &[Vec<f32>], whole: bool) -> f32 {
    let (n, step) = (x.first().map_or(0, Vec::len), RATE as usize / 10);
    let mut l = Loudness::new(x.len());
    let still = vec![0.0; step];
    let mut most = -120.0f32;
    // Danach Stille, damit auch ein Klick ganz in das Fenster passt
    for at in (0..n + 5 * step).step_by(step) {
        let part: Vec<Vec<f32>> = x
            .iter()
            .map(|c| c[at.min(n)..(at + step).min(n)].iter().chain(&still).take(step).copied().collect())
            .collect();
        if whole && at + step > n && at > 0 {
            break;
        }
        l.run(&part.iter().map(Vec::as_slice).collect::<Vec<_>>());
        most = most.max(l.momentary());
    }
    if whole { l.integrated() } else { most }
}
pub fn peak(x: &[Vec<f32>]) -> f32 {
    x.iter().flatten().fold(0.0, |m, x| m.max(x.abs()))
}
/// Auf die gemeinsame Lautheit bringen. `looped`: Die Bremse sieht über die Naht hinweg
pub fn level(x: &mut Sides, looped: bool) {
    let (loud, top) = (loudness(x, looped), peak(x));
    if top < 1e-7 {
        return;
    }
    let most = gain(PEAK + MOST) / top;
    let mut g = gain(LOUD - loud).min(most);
    // Was die Bremse wegnimmt, fehlt an der Lautheit: noch ein wenig nachlegen
    for _ in 0..3 {
        let mut y = x.clone();
        y.iter_mut().flatten().for_each(|x| *x *= g);
        brake(&mut y, looped);
        let off = LOUD - loudness(&y, looped);
        let next = (g * gain(off)).min(most);
        if off.abs() < 0.2 || (next / g - 1.0).abs() < 0.01 {
            *x = y;
            return;
        }
        g = next;
    }
    x.iter_mut().flatten().for_each(|x| *x *= g);
    brake(x, looped);
}
/// Nimmt Spitzen zurück: beginnt 1,5 ms vorher und lässt in 60 ms wieder los
pub fn brake(x: &mut Sides, looped: bool) {
    let (top, n) = (gain(PEAK), x.first().map_or(0, Vec::len));
    if peak(x) <= top {
        return;
    }
    let mut g: Vec<f32> =
        (0..n).map(|i| top / x.iter().fold(top, |m, c| m.max(c.get(i).map_or(0.0, |x| x.abs())))).collect();
    let (up, down) = (1.0 / (0.06 * HZ), 1.0 / (0.0015 * HZ));
    // In einer Schleife zweimal herum: Was am Ende bremst, tut es auch am Anfang
    for _ in 0..if looped { 2 } else { 1 } {
        let mut k = if looped { g[0] } else { 1.0 };
        for v in g.iter_mut().rev() {
            k = (k + down).min(*v);
            *v = k;
        }
        let mut k = if looped { g[n - 1] } else { 1.0 };
        for v in g.iter_mut() {
            k = (k + up).min(*v);
            *v = k;
        }
    }
    x.iter_mut().for_each(|c| c.iter_mut().zip(&g).for_each(|(x, g)| *x *= g));
}
/// Schleife der Länge `n`: Was dahinter kommt, blendet in den Anfang über. Sind beide Enden gleich (Töne), wird es dort
/// nicht lauter, sind sie verschieden (Rauschen), nicht leiser
pub fn lap(x: &[f32], n: usize) -> Vec<f32> {
    let m = (x.len() - n).min(n / 2);
    let (a, b) = (&x[..m], &x[n..n + m]);
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a * b) as f64).sum::<f64>();
    let both = (dot(a, a) * dot(b, b)).sqrt();
    let same = if both > 1e-12 { (dot(a, b) / both).clamp(-0.5, 1.0) as f32 } else { 0.0 };
    let mut o = x[..n].to_vec();
    for i in 0..m {
        let (s, c) = (i as f32 / m as f32 * FRAC_PI_2).sin_cos();
        o[i] = (a[i] * s + b[i] * c) / (1.0 + 2.0 * same * s * c).sqrt();
    }
    o
}
/// Wie sehr es an der Naht einer Schleife springt, im Verhältnis zum größten Schritt sonst. Bis 1 hört man nichts
pub fn seam(x: &[f32]) -> f32 {
    let most = x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    (x[0] - x[x.len() - 1]).abs() / most.max(1e-9)
}
/// Stille am Ende weg, die letzten Millisekunden laufen aus
pub fn trim(x: &mut Sides) {
    let floor = peak(x) * gain(-66.0);
    let end = |c: &Vec<f32>| c.iter().rposition(|x| x.abs() > floor).map_or(0, |i| i + 1);
    let n = x.iter().map(end).max().unwrap_or(0) + 240;
    for c in x {
        c.resize(n, 0.0);
        c.iter_mut().rev().take(384).enumerate().for_each(|(i, x)| *x *= i as f32 / 384.0);
    }
}
/// Spitze in dB
pub fn peak_db(x: &[Vec<f32>]) -> f32 {
    db(peak(x))
}

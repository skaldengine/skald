//! Klang in kurze Fenster zerlegen: Lautstärke, Spektrum in Mel-Bändern, Stimmhaftigkeit und Tonhöhe.

/// Abtastrate der Analyse und Abstand der Fenster
pub const RATE: f32 = 16_000.0;
pub const HOP: usize = 160;
/// Sekunden je Fenster
pub const STEP: f32 = HOP as f32 / RATE;
pub const BANDS: usize = 20;
const WIN: usize = 400;
const FFT: usize = 512;

#[derive(Clone, Debug)]
pub struct Frame {
    /// Form des Spektrums in dB, Mittelwert 0
    pub band: [f32; BANDS],
    /// Lautstärke in dB
    pub level: f32,
    /// 0..1
    pub voiced: f32,
    /// Tonhöhe in Hz, 0 = keine
    pub pitch: f32,
}

/// Auf andere Abtastrate umrechnen, mit Tiefpass
pub fn resample(x: &[f32], from: f32, to: f32) -> Vec<f32> {
    if (from - to).abs() < 0.5 {
        return x.to_vec();
    }
    let step = from / to;
    // Beim Verkleinern muss vorher weg, was die neue Rate nicht mehr fasst
    let cut = (1.0 / step).min(1.0) * 0.95;
    let half = (12.0 / cut).ceil() as isize;
    (0..(x.len() as f32 / step) as usize)
        .map(|i| {
            // Nach einer Minute wäre f32 hier gröber als ein halber Wert
            let at = i as f64 * step as f64;
            let (mid, part) = (at.floor() as isize, at.fract() as f32);
            let (mut sum, mut all) = (0.0, 0.0);
            for k in mid - half..=mid + half {
                let d = part - (k - mid) as f32;
                let w = 0.5 + 0.5 * (std::f32::consts::PI * d / (half as f32 + 1.0)).cos();
                let p = std::f32::consts::PI * d * cut;
                let s = if p.abs() < 1e-4 { 1.0 } else { p.sin() / p } * w;
                all += s;
                sum += s * x.get(k.max(0) as usize).copied().filter(|_| k >= 0).unwrap_or(0.0);
            }
            sum / all.max(1e-3)
        })
        .collect()
}

/// Grenzen der Bänder in Hz, gleichmäßig in Mel
pub fn edges() -> [f32; BANDS + 2] {
    let mel = |f: f32| 1127.0 * (1.0 + f / 700.0).ln();
    let (a, b) = (mel(90.0), mel(7600.0));
    std::array::from_fn(|i| 700.0 * (((a + (b - a) * i as f32 / (BANDS + 1) as f32) / 1127.0).exp() - 1.0))
}

fn fft(re: &mut [f32; FFT], im: &mut [f32; FFT]) {
    let bits = FFT.trailing_zeros();
    for i in 0..FFT {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= FFT {
        let a = -2.0 * std::f32::consts::PI / len as f32;
        for s in (0..FFT).step_by(len) {
            for k in 0..len / 2 {
                let (sin, cos) = (a * k as f32).sin_cos();
                let (p, q) = (s + k, s + k + len / 2);
                let (r, i) = (re[q] * cos - im[q] * sin, re[q] * sin + im[q] * cos);
                (re[q], im[q]) = (re[p] - r, im[p] - i);
                (re[p], im[p]) = (re[p] + r, im[p] + i);
            }
        }
        len *= 2;
    }
}

/// `x`: Mono mit 16 kHz
pub fn frames(x: &[f32]) -> Vec<Frame> {
    let e = edges();
    let bin = |f: f32| f * FFT as f32 / RATE;
    (0..x.len() / HOP + 1)
        .map(|n| {
            let mid = (n * HOP) as isize;
            let at = |k: isize| if k < 0 { 0.0 } else { x.get(k as usize).copied().unwrap_or(0.0) };
            let (mut re, mut im) = ([0.0; FFT], [0.0; FFT]);
            for (k, r) in re.iter_mut().take(WIN).enumerate() {
                let w = 0.5 - 0.5 * (2.0 * std::f32::consts::PI * (k as f32 + 0.5) / WIN as f32).cos();
                *r = at(mid - WIN as isize / 2 + k as isize) * w;
            }
            fft(&mut re, &mut im);
            let mut band = [0.0; BANDS];
            for (b, out) in band.iter_mut().enumerate() {
                let (lo, mid, hi) = (bin(e[b]), bin(e[b + 1]), bin(e[b + 2]));
                let (mut sum, mut all) = (1e-9, 1e-6);
                for k in lo.floor() as usize..=(hi.ceil() as usize).min(FFT / 2) {
                    let f = k as f32;
                    let w = if f < mid { (f - lo) / (mid - lo) } else { (hi - f) / (hi - mid) }.max(0.0);
                    sum += w * (re[k] * re[k] + im[k] * im[k]);
                    all += w;
                }
                *out = 10.0 * (sum / all).log10();
            }
            let level =
                10.0 * (re[1..FFT / 2].iter().zip(&im[1..]).map(|(a, b)| a * a + b * b).sum::<f32>() + 1e-9).log10();
            shape(&mut band);
            let (voiced, pitch) = pitch(&at, mid);
            Frame { band, level, voiced, pitch }
        })
        .collect()
}
/// Nur die Form zählt: nach unten begrenzt und um den Mittelwert verschoben
pub fn shape(b: &mut [f32; BANDS]) {
    let top = b.iter().copied().fold(f32::MIN, f32::max);
    b.iter_mut().for_each(|v| *v = v.max(top - 42.0));
    let mean = b.iter().sum::<f32>() / BANDS as f32;
    b.iter_mut().for_each(|v| *v -= mean);
}
/// Autokorrelation über 45 ms: Stimmhaftigkeit und Tonhöhe
fn pitch(at: &impl Fn(isize) -> f32, mid: isize) -> (f32, f32) {
    const N: usize = 360;
    // Auf 8 kHz verkleinert genügt für die Tonhöhe
    let v: [f32; N] = std::array::from_fn(|k| {
        let i = mid + (k as isize - N as isize / 2) * 2;
        at(i) + at(i + 1)
    });
    let mean = v.iter().sum::<f32>() / N as f32;
    let v = v.map(|x| x - mean);
    let (mut best, mut lag) = (0.0, 0);
    for l in 20..133 {
        let (mut ab, mut aa, mut bb) = (0.0, 1e-7, 1e-7);
        for k in 0..N - l {
            ab += v[k] * v[k + l];
            aa += v[k] * v[k];
            bb += v[k + l] * v[k + l];
        }
        let r = ab / (aa * bb).sqrt();
        // Kürzere Perioden bevorzugen, sonst gewinnt die doppelte
        let r = r * (1.02 - l as f32 * 0.0006);
        if r > best {
            (best, lag) = (r, l);
        }
    }
    (best.clamp(0.0, 1.0), if best > 0.45 { RATE / 2.0 / lag as f32 } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hears_pitch_and_bands() {
        let tone: Vec<f32> = (0..44_100)
            .map(|i| {
                let t = i as f32 / 44_100.0 * std::f32::consts::TAU * 120.0;
                (1..20).map(|h| (t * h as f32).sin() / h as f32).sum::<f32>() * 0.2
            })
            .collect();
        let f = frames(&resample(&tone, 44_100.0, RATE));
        let m = &f[50];
        assert!((m.pitch - 120.0).abs() < 4.0 && m.voiced > 0.8, "{m:?}");
        // Leiser nach oben
        assert!(m.band[1] > m.band[12]);
        assert!(frames(&vec![0.0; 4000]).iter().all(|f| f.voiced < 0.1 && f.level < -60.0));
    }
}

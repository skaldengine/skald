//! Bild einer Aufnahme: oben die Wellen je Kanal mit der Lautheit, darunter das Spektrum über der Zeit.
use super::{mono, text};
use crate::{
    RATE,
    dsp::{Fft, Loudness},
};
use image::{Rgb, RgbImage};

const LEFT: u32 = 48;
const RIGHT: u32 = 12;
const TOP: u32 = 24;
const WAVE: u32 = 72;
const SPEC: u32 = 420;
const GAP: u32 = 10;
const FOOT: u32 = 22;
const LOW: f32 = 30.0;
const HIGH: f32 = 20000.0;
const GREY: [u8; 3] = [150, 156, 168];
const LINE: [u8; 3] = [44, 48, 58];

/// Farbe für 0..1, von Schwarz über Violett und Orange nach Hellgelb
fn heat(k: f32) -> [u8; 3] {
    const C: [[f32; 3]; 6] = [
        [6.0, 7.0, 14.0],
        [48.0, 18.0, 92.0],
        [136.0, 34.0, 106.0],
        [222.0, 73.0, 72.0],
        [252.0, 162.0, 66.0],
        [252.0, 250.0, 196.0],
    ];
    let k = k.clamp(0.0, 1.0) * 5.0;
    let i = (k as usize).min(4);
    std::array::from_fn(|c| (C[i][c] + (C[i + 1][c] - C[i][c]) * (k - i as f32)) as u8)
}
fn hz_at(row: u32) -> f32 {
    LOW * (HIGH / LOW).powf(1.0 - (row as f32 + 0.5) / SPEC as f32)
}
/// Spektrum einer Spalte: tiefe Töne mit langem Fenster, hohe mit kurzem, damit Schläge scharf bleiben
fn column(m: &[f32], at: usize, fft: &[Fft; 3]) -> Vec<f32> {
    const N: [usize; 3] = [8192, 2048, 512];
    let l: [Vec<f32>; 3] = std::array::from_fn(|i| {
        let a = at.saturating_sub(N[i] / 2);
        fft[i].levels(&m[a.min(m.len())..(a + N[i]).min(m.len())])
    });
    (0..SPEC)
        .map(|y| {
            let (hi, lo) = (hz_at(y), hz_at(y + 1));
            let i = if hi < 300.0 {
                0
            } else if hi < 2500.0 {
                1
            } else {
                2
            };
            let bin = |hz: f32| hz * N[i] as f32 / RATE as f32;
            let (a, b) = (bin(lo), bin(hi));
            // Zwischen zwei Fächern überblenden, über mehrere das lauteste
            if b - a < 1.0 {
                let k = a.floor();
                let v = |k: usize| l[i].get(k).copied().unwrap_or(0.0);
                v(k as usize) + (v(k as usize + 1) - v(k as usize)) * (a - k)
            } else {
                l[i][a as usize..(b as usize + 1).min(l[i].len())].iter().fold(0.0, |m: f32, x| m.max(*x))
            }
        })
        .collect()
}
fn seconds(step: f32, t: f32) -> String {
    if step < 1.0 { format!("{t:.2}s") } else { format!("{t:.0}s") }
}
/// `x`: Kanäle abwechselnd. `title` steht oben links
pub fn picture(x: &[f32], channels: usize, title: &str, width: u32) -> RgbImage {
    let shown = channels.min(8) as u32;
    let wave = if shown > 2 { WAVE / 2 } else { WAVE };
    let top = TOP + shown * (wave + 2) + GAP;
    let w = width.max(300) - LEFT - RIGHT;
    let mut img = RgbImage::from_pixel(w + LEFT + RIGHT, top + SPEC + FOOT, Rgb([16, 17, 22]));
    text::write(&mut img, LEFT as i32, 7, title, [226, 229, 236]);
    let n = (x.len() / channels).max(1);
    let span = |c: u32| {
        (c as usize * n / w as usize, ((c as usize + 1) * n / w as usize).max(c as usize * n / w as usize + 1))
    };
    const NAMES: [&str; 8] = ["L", "R", "C", "LFE", "SL", "SR", "BL", "BR"];
    for ch in 0..shown {
        let mid = TOP + ch * (wave + 2) + wave / 2;
        if channels > 1 {
            text::write(&mut img, 20, mid as i32 - 5, NAMES[ch as usize], GREY);
        }
        for c in 0..w {
            let (a, b) = span(c);
            let part = x[a * channels..(b * channels).min(x.len())].iter().skip(ch as usize).step_by(channels);
            let (lo, hi) = part.fold((0.0f32, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
            let half = (wave / 2) as f32;
            let y = |v: f32| (mid as f32 - v.clamp(-1.0, 1.0) * half) as u32;
            let hot = hi.max(-lo) >= 0.999;
            for p in y(hi)..=y(lo).min(top - 1) {
                img.put_pixel(LEFT + c, p, Rgb(if hot { [255, 96, 80] } else { [104, 178, 226] }));
            }
        }
    }
    let m = mono(x, channels);
    let fft = [Fft::new(8192), Fft::new(2048), Fft::new(512)];
    for c in 0..w {
        for (y, l) in column(&m, (span(c).0 + span(c).1) / 2, &fft).into_iter().enumerate() {
            img.put_pixel(LEFT + c, top + y as u32, Rgb(heat((crate::db(l) + 96.0) / 84.0)));
        }
    }
    axes(&mut img, top, w, n as f32 / RATE as f32);
    curve(&mut img, x, channels, w, top - GAP);
    img
}
fn axes(img: &mut RgbImage, top: u32, w: u32, secs: f32) {
    for (hz, s) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1000.0, "1K"), (2000.0, "2K")]
        .into_iter()
        .chain([(5000.0, "5K"), (10000.0, "10K")])
    {
        let y = top + ((1.0 - (hz / LOW).ln() / (HIGH / LOW).ln()) * SPEC as f32) as u32;
        text::write(img, LEFT as i32 - 8 - text::width(s), y as i32 - 5, s, GREY);
        (LEFT - 5..LEFT).for_each(|x| img.put_pixel(x, y, Rgb(GREY)));
        for x in (LEFT..LEFT + w).step_by(6) {
            let p = img.get_pixel_mut(x, y);
            p.0 = p.0.map(|v| v.saturating_add(34));
        }
    }
    let step = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 30.0, 60.0, 120.0, 300.0, 600.0]
        .into_iter()
        .find(|s| secs / s <= w as f32 / 70.0)
        .unwrap_or(1200.0);
    let mut i = 0;
    while i as f32 * step < secs {
        let t = i as f32 * step;
        let x = LEFT + (t / secs * w as f32) as u32;
        (0..5).for_each(|y| img.put_pixel(x, top + SPEC + y, Rgb(GREY)));
        text::write(img, x as i32 + 3, (top + SPEC + 8) as i32, &seconds(step, t), GREY);
        i += 1;
    }
}
/// Lautheit der letzten 0,4 s als Linie über den Wellen, -60 bis 0 LUFS
fn curve(img: &mut RgbImage, x: &[f32], channels: usize, w: u32, base: u32) {
    let c2 = channels.min(2);
    let own: Vec<Vec<f32>> = (0..c2).map(|c| x.iter().skip(c).step_by(channels).copied().collect()).collect();
    let mut l = Loudness::new(c2);
    let (step, n) = (RATE as usize / 10, own[0].len());
    let line: Vec<f32> = (0..n / step)
        .map(|i| {
            l.run(&own.iter().map(|c| &c[i * step..(i + 1) * step]).collect::<Vec<_>>());
            l.momentary()
        })
        .collect();
    let h = (base - TOP) as f32;
    let mut last = None;
    for c in 0..w {
        let Some(v) = line.get((c as usize * n / w as usize) / step) else { continue };
        let y = TOP + ((-v / 60.0).clamp(0.0, 1.0) * (h - 1.0)) as u32;
        let from = last.unwrap_or(y);
        (from.min(y)..=from.max(y)).for_each(|p| img.put_pixel(LEFT + c, p, Rgb([246, 200, 92])));
        last = Some(y);
    }
    text::write(img, (LEFT + w) as i32 - 116, 7, "YELLOW: LUFS", [246, 200, 92]);
    (LEFT..LEFT + w).for_each(|x| img.put_pixel(x, base, Rgb(LINE)));
}

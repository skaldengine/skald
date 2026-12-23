//! Ein senkrechter Schnitt durch das Land.
use super::letters::{dot, stroke, write};
use crate::land::{Land, Use};
use glam::Vec2;
use image::RgbImage;

/// Bild und Zahlen: je Zeile Meter, Höhe, Wasser (oder `None`)
pub fn section(l: &Land, a: Vec2, b: Vec2, pixels: u32) -> (RgbImage, Vec<(f32, f32, Option<f32>)>) {
    let (w, h) = (pixels.clamp(200, 4096), (pixels / 3).clamp(120, 1200));
    let length = a.distance(b).max(1.0);
    let step = length / w as f32;
    let run: Vec<(f32, f32, Option<f32>)> = (0..w)
        .map(|k| {
            let p = a.lerp(b, k as f32 / (w - 1) as f32);
            let y = l.height(p, step, Use::Walk);
            (k as f32 * step, y, l.water(p).filter(|v| *v > y))
        })
        .collect();
    let (lo, hi) = run.iter().fold((f32::MAX, f32::MIN), |r, p| (r.0.min(p.1), r.1.max(p.2.unwrap_or(p.1))));
    let range = (hi - lo).max(length * 0.08).max(1.0) * 1.25;
    let put = |y: f32| h as f32 - 24.0 - (y - lo) / range * (h as f32 - 44.0);
    let mut out = RgbImage::from_pixel(w, h, image::Rgb([196, 214, 226]));
    for (x, (_, y, water)) in run.iter().enumerate() {
        let top = put(*y) as i32;
        if let Some(v) = water {
            (put(*v) as i32..top).for_each(|j| dot(&mut out, x as i32, j, [70, 130, 170]));
        }
        for j in top..h as i32 {
            dot(&mut out, x as i32, j, if j < top + 3 { [86, 110, 62] } else { [150, 128, 104] });
        }
    }
    let lines =
        [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0].into_iter().find(|s| range / s < 9.0).unwrap_or(500.0);
    let mut y = (lo / lines).ceil() * lines;
    while y < lo + range {
        let j = put(y);
        for x in (0..w as i32).step_by(6) {
            dot(&mut out, x, j as i32, [90, 96, 104]);
        }
        write(&mut out, 4, j as i32 - 9, &format!("{y} m"), [255, 255, 255], 1);
        y += lines;
    }
    for line in &l.lines {
        for (k, here) in run.iter().enumerate().skip(1) {
            let at = |k: usize| a.lerp(b, k as f32 / (w - 1) as f32);
            let side = |k: usize| line.way.within(at(k), 30.0 + step).map(|n| (n.side, n.away));
            if let (Some(p), Some(q)) = (side(k - 1), side(k))
                && p.0 * q.0 <= 0.0
                && p.1.max(q.1) < step * 2.0 + 1.0
            {
                let j = put(here.1);
                stroke(&mut out, Vec2::new(k as f32, j - 2.0), Vec2::new(k as f32, j - 16.0), 1.0, [30, 30, 30]);
                write(&mut out, k as i32 + 3, j as i32 - 24, &line.name, [255, 250, 220], 1);
                break;
            }
        }
    }
    let high = (h as f32 - 44.0) / range * step;
    write(&mut out, 6, h as i32 - 12, &format!("{length:.0} m long, heights x {high:.1}"), [255, 255, 255], 1);
    (out, run)
}

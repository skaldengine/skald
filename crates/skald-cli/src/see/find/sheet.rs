//! Zu jedem Befund ein kleines Bild: ein Ausschnitt, wenn er im Bild liegt, sonst eine eigene Aufnahme des Dings.
use super::Finding;
use crate::{
    engine::{Engine, Eye, Img},
    see::{draw, scan::Scan},
};
use anyhow::Result;

/// So viele Bilder stehen höchstens auf dem Bogen
pub const MOST: usize = 12;
/// Größe eines Bildes
const W: u32 = 480;
const H: u32 = 270;

/// `frame`: Ansicht, die ein Ding ins Bild setzt
pub fn sheet(
    e: &mut Engine,
    s: &Scan,
    all: &[Finding],
    frame: impl Fn(&Engine, &Finding) -> Option<Eye>,
) -> Result<Img> {
    let mut pics = vec![];
    for (i, f) in all.iter().take(MOST).enumerate() {
        let img = match (f.rect, frame(e, f)) {
            (Some(r), _) => crop(s, r),
            (None, Some(eye)) => {
                let ui = std::mem::take(&mut e.game.world.borrow_mut().ui.items);
                let img = e.settle(&eye, 12, true);
                e.game.world.borrow_mut().ui.items = ui;
                fit(&img?, [0.0, 0.0, 1.0, 1.0])
            }
            _ => crop(s, [0, 0, s.seen.w - 1, s.seen.h - 1]),
        };
        let mut img = img;
        // Nummer wie in der Liste
        draw::tag(&mut img, 0, 0, 5, &(i + 1).to_string(), [255, 220, 90]);
        pics.push(img);
    }
    Ok(Img::sheet(&pics, 4.min(pics.len().max(1) as u32)))
}
/// Ausschnitt mit Umgebung, der Befund selbst umrandet
fn crop(s: &Scan, r: [u32; 4]) -> Img {
    let [w, h] = [s.seen.w as f32, s.seen.h as f32];
    let [x0, y0, x1, y1] = [r[0] as f32 / w, r[1] as f32 / h, (r[2] + 1) as f32 / w, (r[3] + 1) as f32 / h];
    // Gleiches Seitenverhältnis wie das Bild, mindestens ein Sechstel davon
    let size = ((x1 - x0).max(y1 - y0) * 1.5).clamp(1.0 / 6.0, 1.0);
    let at = |a: f32, b: f32| ((a + b - size) * 0.5).clamp(0.0, 1.0 - size);
    let (x, y) = (at(x0, x1), at(y0, y1));
    let mut out = fit(&s.img, [x, y, size, size]);
    let px = |v: f32, o: f32, n: u32| (((v - o) / size * n as f32) as i32).clamp(0, n as i32 - 1);
    let [a, b, c, d] = [px(x0, x, W), px(y0, y, H), px(x1, x, W), px(y1, y, H)];
    draw::frame(&mut out, [a, b, c, d], [255, 60, 40]);
    out
}
/// Teil eines Bildes (Anteile: links, oben, Breite, Höhe) in der Größe des Bogens
fn fit(i: &Img, [x, y, w, h]: [f32; 4]) -> Img {
    let mut px = Vec::with_capacity((W * H * 4) as usize);
    let from = |k: u32, n: u32, o: f32, len: f32, size: u32| {
        let a = (o + len * k as f32 / n as f32) * size as f32;
        let b = (o + len * (k + 1) as f32 / n as f32) * size as f32;
        let a = (a as u32).min(size - 1);
        a..(b as u32).clamp(a + 1, size)
    };
    for v in 0..H {
        let rows = from(v, H, y, h, i.h);
        for u in 0..W {
            let cols = from(u, W, x, w, i.w);
            let (mut sum, mut n) = ([0u32; 3], 0);
            for r in rows.clone() {
                for c in cols.clone() {
                    let k = ((r * i.w + c) * 4) as usize;
                    (0..3).for_each(|j| sum[j] += i.px[k + j] as u32);
                    n += 1;
                }
            }
            px.extend(sum.map(|s| (s / n) as u8));
            px.push(255);
        }
    }
    Img { w: W, h: H, px }
}

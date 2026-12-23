//! Eine Karte: Schummerung, Höhenlinien, Wasser, Straßen, Wald, Namen, Maßstab.
use super::letters::{stroke, width, write};
use crate::{
    desc::SplineKind,
    flora::Flora,
    land::{Land, Use},
    mask::Facts,
    noise::smooth,
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use image::{Rgb, RgbImage};
use rayon::prelude::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Show {
    #[default]
    Map,
    Slope,
    Moist,
    Light,
    Ground,
    Plants,
}
#[derive(Clone, Copy, Debug)]
pub struct MapDesc {
    pub at: Vec2,
    /// Kante in Metern
    pub size: f32,
    pub pixels: u32,
    pub show: Show,
}
/// Farben der acht Böden
const GROUND: [[f32; 3]; 8] = [
    [112.0, 138.0, 82.0],
    [140.0, 136.0, 130.0],
    [150.0, 118.0, 84.0],
    [214.0, 200.0, 152.0],
    [226.0, 230.0, 236.0],
    [92.0, 104.0, 60.0],
    [122.0, 92.0, 74.0],
    [176.0, 164.0, 110.0],
];
/// Höhenfarben: Tal grün, Hang ocker, Gipfel weiß
fn tint(t: f32) -> Vec3 {
    const C: [[f32; 3]; 5] = [
        [122.0, 156.0, 104.0],
        [164.0, 178.0, 120.0],
        [200.0, 186.0, 140.0],
        [178.0, 158.0, 140.0],
        [240.0, 240.0, 242.0],
    ];
    let u = t.clamp(0.0, 0.9999) * 4.0;
    Vec3::from(C[u as usize]).lerp(C[u as usize + 1].into(), u.fract())
}
/// Abstand der Höhenlinien, sodass man sie zählen kann
fn spacing(range: f32) -> f32 {
    [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|s| range / s < 30.0).unwrap_or(200.0)
}

pub fn map(l: &Land, flora: Option<&Flora>, d: &MapDesc) -> RgbImage {
    let n = d.pixels.clamp(64, 4096) as usize;
    let step = d.size / n as f32;
    let lo = d.at - d.size * 0.5;
    let at = |i: usize, j: usize| lo + (Vec2::new(i as f32, j as f32) + 0.5) * step;
    let m = n + 1;
    let h: Vec<f32> = (0..m * m).into_par_iter().map(|k| l.height(at(k % m, k / m), step, Use::Walk)).collect();
    let (low, high) = h.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
    let (low, range) = (low, (high - low).max(1.0));
    let line = spacing(range);
    let mut out = RgbImage::new(n as u32, n as u32);
    let pixels: Vec<[u8; 3]> = (0..n * n)
        .into_par_iter()
        .map(|k| {
            let (i, j) = (k % n, k / n);
            let y = h[j * m + i];
            let (r, b) = (h[j * m + i + 1], h[(j + 1) * m + i]);
            let g = Vec2::new(r - y, b - y) / step;
            let p = at(i, j);
            let f = l.setting().facts_on(p, y, g);
            let mut c = color(l, flora, d.show, p, &f, (y - low) / range, step);
            // Licht von Nordwest, wie auf Karten üblich
            let light = Vec3::new(-g.x, 1.0, -g.y).normalize().dot(Vec3::new(-0.55, 0.65, -0.55).normalize());
            c *= 0.45 + 0.75 * light.max(0.0);
            if d.show == Show::Map || d.show == Show::Plants {
                let band = |v: f32, s: f32| (v / s).floor() as i32;
                if band(y, line * 5.0) != band(r, line * 5.0) || band(y, line * 5.0) != band(b, line * 5.0) {
                    c *= 0.62;
                } else if band(y, line) != band(r, line) || band(y, line) != band(b, line) {
                    c *= 0.82;
                }
            }
            if let Some(w) = l.water(p).filter(|w| *w > y) {
                let deep = 1.0 - (-(w - y) / 4.0).exp();
                c = Vec3::new(104.0, 168.0, 196.0).lerp(Vec3::new(38.0, 88.0, 134.0), deep) * (0.92 + 0.08 * light);
            }
            c.to_array().map(|v| v.clamp(0.0, 255.0) as u8)
        })
        .collect();
    out.pixels_mut().zip(pixels).for_each(|(o, c)| *o = Rgb(c));
    let put = |p: Vec2| (p - lo) / step;
    lines(l, &mut out, d, step, &put);
    if let Some(f) = flora.filter(|_| d.show == Show::Plants) {
        dots(l, f, &mut out, d, &put);
    }
    names(l, &mut out, d, &put);
    legend(&mut out, d, line, step);
    out
}
fn color(l: &Land, flora: Option<&Flora>, show: Show, p: Vec2, f: &Facts, t: f32, step: f32) -> Vec3 {
    let heat = |v: f32| Vec3::new(60.0, 70.0, 120.0).lerp(Vec3::new(250.0, 210.0, 90.0), v.clamp(0.0, 1.0));
    match show {
        Show::Map | Show::Plants => {
            let c = tint(t).lerp(Vec3::new(150.0, 146.0, 142.0), smooth(32.0, 48.0, f.slope) * 0.7);
            let wood = if flora.is_some() { l.canopy(p) } else { 0.0 };
            c.lerp(Vec3::new(62.0, 98.0, 58.0), wood * 0.75)
        }
        Show::Slope => heat(f.slope / 60.0),
        Show::Moist => Vec3::new(214.0, 190.0, 130.0).lerp(Vec3::new(30.0, 90.0, 160.0), f.moist),
        Show::Light => heat(f.light),
        Show::Ground => {
            let w = l.paint(p, f, step);
            w.iter().zip(GROUND).map(|(w, c)| Vec3::from(c) * *w).sum()
        }
    }
}
fn lines(l: &Land, out: &mut RgbImage, d: &MapDesc, step: f32, put: &dyn Fn(Vec2) -> Vec2) {
    for line in l.lines.iter().filter(|l| !l.bare()) {
        let (c, edge) = match line.kind {
            SplineKind::River => ([84, 150, 184], false),
            SplineKind::Road => ([250, 226, 150], true),
            SplineKind::Path => ([150, 104, 66], false),
            _ => ([70, 62, 60], false),
        };
        let every = ((step * 2.0 / line.way.step()) as usize).max(1);
        let p: Vec<(Vec2, f32)> = line.way.points().step_by(every).map(|s| (put(s.pos.xz()), s.width / step)).collect();
        let on = |a: Vec2| a.cmpgt(Vec2::splat(-60.0)).all() && a.cmplt(Vec2::splat(d.pixels as f32 + 60.0)).all();
        for border in [true, false] {
            if border && !edge {
                continue;
            }
            for w in p.windows(2).filter(|w| on(w[0].0)) {
                let wide = w[0].1.max(if edge { 3.0 } else { 1.0 }) + if border { 2.0 } else { 0.0 };
                // Breite Flüsse zeichnet schon das Wasser
                if line.river.is_none() || w[0].1 < 1.5 {
                    stroke(out, w[0].0, w[1].0, wide - 1.0, if border { [90, 70, 50] } else { c });
                }
            }
        }
    }
}
fn dots(l: &Land, f: &Flora, out: &mut RgbImage, d: &MapDesc, put: &dyn Fn(Vec2) -> Vec2) {
    let half = Vec2::splat(d.size * 0.5);
    let far = if d.size > 1500.0 {
        900.0
    } else if d.size > 300.0 {
        250.0
    } else {
        0.0
    };
    const C: [[u8; 3]; 8] = [
        [30, 84, 40],
        [96, 140, 40],
        [176, 60, 60],
        [120, 110, 104],
        [210, 160, 40],
        [150, 80, 170],
        [40, 120, 130],
        [230, 230, 230],
    ];
    for p in f.plants(l, d.at - half, d.at + half, far, &HashSet::new()) {
        let q = put(p.pos.xz());
        let r = (f.kinds[p.kind as usize].desc.spacing * 0.22 * p.scale * d.pixels as f32 / d.size).max(1.0);
        stroke(out, q, q, r, C[p.kind as usize % 8]);
    }
}
fn names(l: &Land, out: &mut RgbImage, d: &MapDesc, put: &dyn Fn(Vec2) -> Vec2) {
    let mut all: Vec<(Vec2, &str, [u8; 3])> = vec![];
    for line in l.lines.iter().filter(|l| !l.bare() && l.way.length() * d.pixels as f32 / d.size > 60.0) {
        let c = if line.river.is_some() { [170, 220, 250] } else { [255, 244, 214] };
        // In der Mitte dessen, was zu sehen ist
        let seen: Vec<Vec2> = line
            .way
            .points()
            .step_by(20)
            .map(|s| s.pos.xz())
            .filter(|p| (*p - d.at).abs().max_element() < d.size * 0.45)
            .collect();
        if let Some(p) = seen.get(seen.len() / 2) {
            all.push((*p, &line.name, c));
        }
    }
    all.extend(l.lakes.iter().map(|l| ((l.lo + l.hi) * 0.5, l.name.as_str(), [170, 220, 250])));
    // Gegenden, die nur Höhe oder Steigung nennen, liegen überall und haben keine Mitte
    for r in l.desc.region.iter().filter(|r| r.place.at.is_some() || !r.place.area.is_empty()) {
        let w = &r.place;
        let mid =
            w.at.map(Vec2::from)
                .unwrap_or_else(|| w.area.iter().map(|p| Vec2::from(*p)).sum::<Vec2>() / w.area.len().max(1) as f32);
        all.push((mid, &r.name, [255, 255, 255]));
    }
    for (p, name, c) in all {
        let q = put(p);
        write(out, q.x as i32 - width(name, 1) / 2, q.y as i32 - 12, name, c, 1);
    }
}
/// Maßstab, Abstand der Linien, Koordinaten am Rand
fn legend(out: &mut RgbImage, d: &MapDesc, line: f32, step: f32) {
    let n = out.width() as i32;
    let raw = d.size * 0.2;
    let ten = 10f32.powf(raw.log10().floor());
    let len = [5.0, 2.0, 1.0].into_iter().map(|k| k * ten).find(|v| *v <= raw).unwrap_or(ten);
    let y = (n - 14) as f32;
    let a = Vec2::new(12.0, y);
    stroke(out, a, a + Vec2::X * (len / step), 3.0, [20, 22, 24]);
    stroke(out, a, a + Vec2::X * (len / step), 1.0, [255, 255, 255]);
    write(out, 12, n - 30, &format!("{len} m, lines every {line} m, north is up"), [255, 255, 255], 1);
    let grid = len;
    let lo = d.at - d.size * 0.5;
    let mut x = (lo.x / grid).ceil() * grid;
    while x < lo.x + d.size {
        write(out, ((x - lo.x) / step) as i32 + 2, 3, &format!("{x}"), [240, 240, 240], 1);
        stroke(out, Vec2::new((x - lo.x) / step, 0.0), Vec2::new((x - lo.x) / step, 6.0), 1.0, [255, 255, 255]);
        x += grid;
    }
    let mut z = (lo.y / grid).ceil() * grid;
    while z < lo.y + d.size {
        write(out, 9, ((z - lo.y) / step) as i32 - 3, &format!("{z}"), [240, 240, 240], 1);
        stroke(out, Vec2::new(0.0, (z - lo.y) / step), Vec2::new(6.0, (z - lo.y) / step), 1.0, [255, 255, 255]);
        z += grid;
    }
}

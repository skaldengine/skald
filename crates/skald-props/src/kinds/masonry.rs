//! Gemauertes: Schichten aus einzelnen Steinen, Bogen, Säule, Stufen, Brücke, Brunnenschacht.
use crate::{
    cut::Cut,
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Vec3};
use skald_asset::make::{fbm, st};
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Zusammenhängende Stücke auf der Strecke −half..half, auf denen `f` gilt
pub fn spans(half: f32, f: impl Fn(f32) -> bool) -> Vec<(f32, f32)> {
    let n = (half * 2.0 / 0.04).ceil() as usize;
    let at = |i: usize| half * (2.0 * i as f32 / n as f32 - 1.0);
    let mut v: Vec<(f32, f32)> = vec![];
    for i in 0..n {
        if f((at(i) + at(i + 1)) * 0.5) {
            match v.last_mut().filter(|l| l.1 >= at(i) - 1e-4) {
                Some(l) => l.1 = at(i + 1),
                None => v.push((at(i), at(i + 1))),
            }
        }
    }
    v
}
/// Mauer an x entlang, `half` tief in z, von `lo` bis `hi`. `solid`: Steht an dieser Stelle etwas?
pub fn courses(k: &mut Kit, long: f32, half: f32, y: (f32, f32), rise: f32, solid: impl Fn(f32, f32) -> bool) {
    let rows = times(y.1 - y.0, rise);
    let high = (y.1 - y.0) / rows as f32;
    let c = k.stone();
    for j in 0..rows {
        let mid = y.0 + (j as f32 + 0.5) * high;
        for (a, b) in spans(long, |x| solid(x, mid)) {
            // Mörtel hinter den Fugen, damit niemand hindurchsieht
            let core = V((b - a) * 0.5 - 0.02, high * 0.5, half - 0.035);
            if core.x > 0.03 {
                k.bar("mortar", V((a + b) * 0.5, mid, 0.0), core, c.moss(0.0).tight(2.0, 2.0, 2.0));
            }
            let mut x = a;
            while x < b - 1e-3 {
                let mut wide = k.vary(high * 1.9, 0.45);
                // Kein Splitter am Ende
                if b - x - wide < high * 0.7 {
                    wide = b - x;
                }
                let (dz, turn) = (k.s() * 0.012 * (0.4 + k.wear), k.lean(0.5));
                let size = V(wide * 0.5 - 0.003, high * 0.5 - 0.003, half);
                k.tilt("stone", V(x + wide * 0.5, mid, dz), size, turn, c);
                x += wide;
            }
        }
    }
}
/// Bogen aus Keilsteinen um `at`, Halbmesser innen, Dicke des Rings, halbe Tiefe, halber Winkel in Grad
pub fn ring(k: &mut Kit, at: Vec3, inner: f32, high: f32, half: f32, angle: f32) {
    let angle = angle.to_radians();
    let n = times(2.0 * angle * inner, 0.34) | 1;
    let each = angle / n as f32;
    let r = inner + high * 0.5;
    for a in row(n, angle) {
        let (c, dr, dz) = (k.stone(), k.s() * 0.01 * k.wear, k.s() * 0.012 * k.wear);
        k.body("stone", V(each * r * 0.985, high * 0.5, half), c, Affine3A::from_translation(at), |p| {
            let ((s, co), r) = ((a + p.x / r).sin_cos(), r + p.y + dr);
            V(s * r, co * r, p.z + dz)
        });
    }
}
/// Mauerstück mit Deckplatten. Je älter, desto mehr fehlt oben
pub fn wall(k: &mut Kit) {
    let (h, cap) = (k.size * 0.5, (k.size.y * 0.06).clamp(0.05, 0.12));
    let (top, seed) = (k.size.y - cap, k.seed());
    let gone = (k.wear - 0.55).max(0.0) * 2.0;
    let edge = move |x: f32| top - gone * top * 0.5 * st(0.05, 0.6, fbm(x * 0.9 + 4.0, 3.0, 3, seed));
    courses(k, h.x, h.z - 0.03, (0.0, top), 0.24, |x, y| y < edge(x));
    let c = k.stone();
    for x in row(times(k.size.x, 0.62), h.x) {
        let half = h.x / times(k.size.x, 0.62) as f32;
        if edge(x) > top - 0.01 {
            let turn = k.lean(1.2);
            k.tilt("stone", V(x, top + cap * 0.5, 0.0), V(half - 0.004, cap * 0.5, h.z), turn, c);
        }
    }
    let solid = if gone > 0.0 { Solid::Mesh } else { Solid::Box(V(0.0, h.y, 0.0), h, 0.0) };
    k.solid(solid);
}
/// Torbogen in einer Mauer
pub fn arch(k: &mut Kit) {
    let h = k.size * 0.5;
    let ring_high = (k.size.x * 0.085).clamp(0.16, 0.4);
    // Die Öffnung ist ein Halbkreis auf geraden Wangen
    let open = (h.x - (k.size.x * 0.17).max(0.3)).min(k.size.y - ring_high - 0.35);
    let spring = k.size.y - ring_high - 0.22 - open;
    let far = open + ring_high * 0.55;
    let top = k.size.y - 0.12;
    courses(
        k,
        h.x,
        h.z - 0.02,
        (0.0, top),
        0.27,
        |x, y| {
            if y < spring { x.abs() > open } else { x.hypot(y - spring) > far }
        },
    );
    ring(k, V(0.0, spring, 0.0), open, ring_high, h.z + 0.02, 90.0);
    let c = k.stone();
    for s in [-1.0, 1.0] {
        let x = s * (open + (h.x - open) * 0.5);
        // Kämpfer, auf dem der Bogen sitzt
        k.bar("stone", V(x - s * 0.02, spring - 0.06, 0.0), V((h.x - open) * 0.5 + 0.03, 0.06, h.z + 0.05), c);
    }
    let n = times(k.size.x, 0.7);
    for x in row(n, h.x) {
        k.bar("stone", V(x, k.size.y - 0.06, 0.0), V(h.x / n as f32 - 0.003, 0.06, h.z + 0.04), c);
    }
    k.solid(Solid::Mesh);
}
/// Säule mit Kanneluren, Basis und Kapitell
pub fn column(k: &mut Kit) {
    let (w, tall, c) = (k.size.x * 0.5, k.size.y, k.stone());
    let (r, foot) = (w * 0.72, w * 0.36);
    k.bar("stone", V(0.0, foot * 0.5, 0.0), V(w, foot * 0.5, w), c);
    let top = tall - w * 0.52;
    let soft = Cut { rough: c.rough * 0.4, ..c };
    let bulge = |y: f32, h: f32, out: f32| {
        (0..=6).map(move |i| {
            let (s, co) = (PI * i as f32 / 6.0).sin_cos();
            (r * 1.02 + out * s, y + h * 0.5 * (1.0 - co))
        })
    };
    let base = foot + w * 0.42;
    let mut line = vec![(0.0, foot - 0.01), (r * 1.02, foot - 0.01)];
    line.extend(bulge(foot, w * 0.22, w * 0.22));
    line.extend(bulge(foot + w * 0.26, w * 0.14, w * 0.10));
    line.extend([(r * 1.02, base), (0.0, base)]);
    k.spin("stone", &line, soft.tight(0.5, 0.5, 1.0));
    // Der Schaft schwillt an und wird oben schlanker, die Trommeln sieht man an den Fugen
    let drums = times(top - base, 1.1);
    let each = (top - base) / drums as f32;
    for i in 0..drums {
        let (a, b) = (base + each * i as f32, base + each * (i + 1) as f32);
        let at = |y: f32| r * (1.0 - 0.15 * st(0.25, 1.1, (y - base) / (top - base)));
        let line = [(0.0, a), (at(a) - 0.012, a), (at(a), a + 0.012), (at(b), b - 0.012), (at(b) - 0.012, b), (0.0, b)];
        let turn = k.s() * 0.01 * k.wear;
        // 96 Ecken ringsum, vier je Rinne
        let around = TAU * r / 96.0 / c.cell;
        k.wheel("stone", &line, soft.tight(around, 1.0, 1.0), |a, _| 1.0 - 0.065 * ((a + turn) * 12.0).cos().powi(2));
    }
    let cap =
        [(0.0, top), (r * 0.9, top), (r * 0.93, top + w * 0.05), (w * 0.94, top + w * 0.24), (0.0, top + w * 0.24)];
    k.spin("stone", &cap, soft);
    k.bar("stone", V(0.0, tall - w * 0.14, 0.0), V(w, w * 0.14, w), c);
    k.solid(Solid::Round(V(0.0, tall * 0.5, 0.0), r, tall * 0.5));
    k.solid_box(V(0.0, foot * 0.5, 0.0), V(w, foot * 0.5, w));
}
/// Steinerne Stufen, hinauf nach −z
pub fn steps(k: &mut Kit) {
    let (h, n, c) = (k.size * 0.5, times(k.size.y, 0.17), k.stone());
    let (rise, run) = (k.size.y / n as f32, k.size.z / n as f32);
    for i in 0..n {
        let (y, front) = ((i as f32 + 0.5) * rise, h.z - i as f32 * run);
        // Vorn liegen Steine, die man sieht, dahinter reicht die Füllung bis zum Ende
        let deep = (run + 0.12).min(front + h.z);
        let blocks = times(k.size.x, 0.75);
        for x in row(blocks, h.x) {
            let (dz, turn) = (k.s() * 0.012 * k.wear, k.lean(0.5));
            let half = V(h.x / blocks as f32 - 0.002, rise * 0.5, deep * 0.5);
            k.tilt("stone", V(x, y, front - deep * 0.5 + dz), half, turn, c);
        }
        let rest = front + h.z - deep;
        if rest > 0.05 {
            k.bar("stone", V(0.0, y, -h.z + rest * 0.5), V(h.x - 0.012, rise * 0.5, rest * 0.5), c);
        }
    }
    k.solid(Solid::Mesh);
}
/// Wendeltreppe aus Keilstufen um eine Spindel
pub fn spiral(k: &mut Kit) {
    let (r, n, c) = (k.size.x * 0.5, times(k.size.y, 0.19), k.stone());
    let (rise, core) = (k.size.y / n as f32, (r * 0.13).max(0.08));
    let each = 24.0f32.to_radians();
    for i in 0..n {
        let (a, y) = (i as f32 * each, (i as f32 + 0.5) * rise);
        let long = (r - core) * 0.5 + 0.02;
        k.body("stone", V(long, rise * 0.62, 0.5), c.tight(1.0, 1.0, 2.1 / r), Affine3A::IDENTITY, |p| {
            // Unten läuft die Stufe schräg zur nächsten, das spart Stein und Kopfhöhe
            let slope = if p.y < 0.0 { 0.5 * rise * p.z } else { 0.0 };
            let ((s, co), r) = ((a + p.z * each * 1.12).sin_cos(), core - 0.02 + long + p.x);
            V(co * r, y + p.y - rise * 0.12 + slope, s * r)
        });
    }
    k.spin("stone", &[(0.0, 0.0), (core, 0.0), (core, k.size.y + 0.02), (0.0, k.size.y + 0.02)], c);
    k.solid(Solid::Mesh);
}
/// Steinbrücke über z: ein Bogen, Fahrbahn, Brüstungen
pub fn bridge(k: &mut Kit) {
    let h = k.size * 0.5;
    let (para, thick) = (0.85f32.min(k.size.y * 0.4), 0.3);
    let (deck, top) = (k.size.y - para, k.size.y - 0.1);
    // Ein flacher Kreisbogen zwischen den Widerlagern
    let (half, rise) = (h.z - (h.z * 0.18).max(0.4), (deck - thick - 0.2).max(0.3));
    let (rise, below) = (rise.min(half), (rise - half).max(0.0));
    let big = (half * half + rise * rise) / (2.0 * rise);
    let mid = below + rise - big;
    let c = k.stone();
    k.turned(90.0, |k| {
        for s in [-1.0, 1.0] {
            k.moved(V(0.0, 0.0, s * (h.x - 0.17)), |k| {
                courses(k, h.z, 0.17, (0.0, deck), 0.26, |x, y| {
                    let out = if y < mid { x.abs() > half } else { x.hypot(y - mid) > big + thick * 0.5 };
                    out && (y > below || x.abs() > half)
                });
                courses(k, h.z, 0.15, (deck, top), 0.25, |_, _| true);
                let n = times(k.size.z, 0.7);
                for x in row(n, h.z) {
                    let turn = k.lean(0.6);
                    let half = V(h.z / n as f32 - 0.004, 0.055, 0.21);
                    k.tilt("stone", V(x, k.size.y - 0.055, 0.0), half, turn, c);
                }
            });
        }
        ring(k, V(0.0, mid, 0.0), big, thick, h.x + 0.01, (half / big).min(1.0).asin().to_degrees());
    });
    // Pflaster, zur Mitte ein wenig gewölbt
    let (n, m) = (times(k.size.z, 0.55), times(k.size.x - 0.68, 0.5));
    for z in row(n, h.z) {
        for x in row(m, h.x - 0.34) {
            let (dy, turn) = (k.s() * 0.008, k.lean(0.7));
            let half = V((h.x - 0.34) / m as f32 - 0.003, 0.08, h.z / n as f32 - 0.003);
            k.tilt("stone", V(x, deck - 0.03 + dy, z), half, turn, c);
        }
    }
    k.solid(Solid::Mesh);
}

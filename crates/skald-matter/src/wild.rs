//! Boden, auf dem etwas wächst oder liegt: Wald, Moos, Rasen, Flusskiesel.
use crate::{
    Look,
    field::{crumbs, loam, strewn},
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, st};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Waldboden: Nadeln, Ästchen und altes Laub auf Humus, dazwischen Moos. Abgenutzt = ausgetreten bis auf die Erde
pub fn forest_floor(l: &Look) -> Surface {
    let (t, tone) = (l.tile(181), l.tone(0.215, 0.115, 0.055));
    Surface::new(l.px, 2.4, 0.075, |p| {
        let (big, mid, fine) =
            (t.fbm(p, [3; 2], 5, 0.58, 1), t.fbm(p, [15; 2], 4, 0.6, 2), t.fbm(p, [150; 2], 3, 0.62, 3));
        let (e, id) = crumbs(t, p, 24, 4);
        let ground = 0.24 + 0.20 * big + 0.10 * mid;
        let (mut h, mut c) = (ground + 0.10 * e, loam(t, p, V(0.082, 0.058, 0.038), e, id));
        let bare = st(0.10, 0.45, t.fbm(p, [4; 2], 5, 0.6, 5) + 0.45 * l.wear - 0.12);
        // Verrottetes Laub, flach und dunkel
        for k in 0..2 {
            strewn(t, p, 17, 10 + k, Vec2::new(0.60, 0.34), (0.0, 1.0), |b| {
                let wide = (1.0 - b.u * b.u).max(0.0).powf(0.7) * (0.85 + 0.15 * (b.u * 22.0).sin());
                let up = ground + 0.06 + 0.10 * b.more + 0.05 * b.v * b.v + 0.03 * b.u;
                if b.v.abs() < wide && b.id > 0.35 + 0.6 * bare && up > h {
                    let rib = st(0.10, 0.02, b.v.abs())
                        .max(0.5 * st(0.12, 0.0, ((b.u * 4.0 - b.v.abs()).fract() - 0.5).abs()));
                    let own = mix(V(0.120, 0.070, 0.038), V(0.300, 0.165, 0.070), b.more);
                    (h, c) = (up + 0.01 * rib, own * (1.0 + 0.35 * mid + 0.30 * rib + 0.2 * fine));
                }
            });
        }
        // Nadeln in Lagen, jede wirft einen schmalen Schatten auf die unter ihr
        for k in 0..7 {
            strewn(t, p, 30, 20 + k, Vec2::new(0.62, 0.024), (0.0, 1.0), |b| {
                let up = ground + 0.05 + 0.024 * k as f32 + 0.05 * b.more;
                if b.id > 0.12 + 0.85 * bare && up > h {
                    let own = mix(tone * V(0.55, 0.55, 0.60), tone * V(1.55, 1.50, 1.35), b.more);
                    (h, c) = (up, own * (0.62 + 0.05 * k as f32) * (1.0 - 0.45 * b.v * b.v));
                }
            });
        }
        // Moos wächst über alles, was lange liegt
        let green = st(0.05, 0.27, t.fbm(t.warp(p, 6, 0.04, 40), [4; 2], 6, 0.6, 41) + 0.12 * mid - 0.25 * bare);
        let tuft = t.billow(p, [44; 2], 3, 0.6, 42) + 0.5 * fine;
        let up = ground + 0.10 + 0.16 * green + 0.07 * tuft;
        if green > 0.0 && up > h {
            let k = st(0.0, 0.05, up - h) * st(0.0, 0.25, green);
            c = mix(c, mix(V(0.045, 0.070, 0.016), V(0.130, 0.190, 0.045), 0.5 + 0.8 * tuft + 0.4 * mid), k);
            h += (up - h) * k;
        }
        // Zuletzt Ästchen
        for k in 0..2 {
            strewn(t, p, 9, 60 + k, Vec2::new(0.95, 0.030), (0.0, 1.0), |b| {
                let round = (1.0 - b.v * b.v).sqrt();
                let up = ground + 0.20 + 0.10 * b.more + 0.07 * round;
                if b.id > 0.62 && up > h {
                    (h, c) = (up, V(0.155, 0.130, 0.105) * (0.45 + 0.65 * round) * (1.0 + 0.8 * fine + 0.5 * mid));
                }
            });
        }
        Texel::new(c.max(Vec3::ZERO), h, 0.94)
    })
}
/// Kiesel aus dem Fluss: rund, glatt, in allen Größen, feiner Sand in den Lücken
pub fn pebbles(l: &Look) -> Surface {
    let (t, tone) = (l.tile(182), l.tone(0.245, 0.235, 0.215));
    Surface::new(l.px, 1.6, 0.055, |p| {
        let (big, mid, fine) =
            (t.fbm(p, [3; 2], 5, 0.55, 1), t.fbm(p, [30; 2], 4, 0.6, 2), t.fbm(p, [170; 2], 3, 0.6, 3));
        let q = t.warp(p, 14, 0.010, 4);
        let sand = 0.13 + 0.10 * big + 0.04 * fine;
        let (mut h, mut c, mut rough) = (sand, tone * V(0.72, 0.64, 0.50) * (1.0 + 0.35 * fine), 0.94);
        for (k, (n, keep, high)) in
            [(64, 0.10, 0.20), (38, 0.25, 0.34), (22, 0.42, 0.54), (13, 0.66, 0.82)].into_iter().enumerate()
        {
            let (a, b, id) = t.cells(q + 0.023 * k as f32, n, 10 + k as u32);
            // Rund, aber nie über den Nachbarn hinaus
            let r = 0.62 + 0.30 * (id * 13.0 % 1.0);
            let dome = (1.0 - (a / r).powi(2)).max(0.0) * st(0.0, 0.22, b - a);
            let top = high * (0.30 + 0.70 * dome.powf(0.55)) + 0.05 * big;
            if id > keep && dome > 0.01 && top > h {
                let (r1, r2, r3) = (id * 37.0 % 1.0, id * 61.0 % 1.0, id * 97.0 % 1.0);
                let own = if r3 > 0.93 {
                    V(1.9, 1.85, 1.75)
                } else if r3 > 0.82 {
                    V(1.15, 0.66, 0.46)
                } else {
                    mix(V(0.62, 0.68, 0.76), V(1.35, 1.16, 0.88), r1)
                };
                // Manche sind gebändert oder gesprenkelt
                // Ganze Zahlen, damit die Streifen über den Rand der Kachel laufen
                let turn = (r1 * 20.0).round();
                let band = ((q.x * turn + q.y * (20.0 - turn) + r2 + 0.3 * mid) * TAU).sin();
                let lines = 0.22 * band * st(0.60, 0.75, r2);
                let speck = 0.45 * fine * st(0.45, 0.15, r2);
                let foot = 0.40 + 0.60 * st(0.0, 0.40, dome);
                let c1 = tone * own * (0.55 + 0.75 * r2) * (1.0 + lines + speck + 0.16 * mid) * foot;
                (h, c, rough) = (top + 0.008 * fine, c1.max(Vec3::ZERO), 0.52 + 0.26 * r1);
            }
        }
        // Zwischen den Steinen liegt Schlamm, wenn sie lange liegen
        let silt = st(0.10, -0.12, h - 0.42 - 0.4 * big) * l.wear;
        let c = mix(c, tone * V(0.50, 0.42, 0.31) * (1.0 + 0.4 * fine), 0.65 * silt);
        Texel::new(c, h, rough + (0.94 - rough) * silt)
    })
}
/// Moospolster, dicht an dicht. Abgenutzt = stellenweise vertrocknet
pub fn moss(l: &Look) -> Surface {
    let (t, tone) = (l.tile(183), l.tone(0.090, 0.145, 0.030));
    Surface::new(l.px, 1.2, 0.050, |p| {
        let q = t.warp(p, 5, 0.045, 1);
        let (a, b, id) = t.cells(q, 7, 2);
        let cushion = (1.0 - (a / 0.95).powi(2)).max(0.0) * st(0.0, 0.30, b - a);
        let (big, mid) = (t.fbm(p, [4; 2], 5, 0.58, 3), t.billow(p, [22; 2], 4, 0.58, 4));
        // Jedes Pflänzchen ist ein kleiner Stern
        let ((c, _, k), (d, _, m)) = (t.cells(p, 120, 5), t.cells(p + 0.0137, 150, 6));
        let (s1, s2) = ((1.0 - c * 1.25).max(0.0), (1.0 - d * 1.25).max(0.0));
        let (star, own) = if s1 + 0.25 * k > s2 + 0.25 * m { (s1, k) } else { (s2, m) };
        let hair = t.fbm(p, [250; 2], 2, 0.6, 7);
        let dry = st(0.08, 0.45, big + 0.35 * mid + 0.25 * (id - 0.5)) * l.wear;
        let light = 0.26 + 0.50 * star + 0.30 * cushion + 0.20 * own + 0.18 * mid + 0.16 * hair;
        let green = mix(tone * V(0.70, 0.82, 0.75), tone * V(1.45, 1.22, 1.10), id * 0.6 + 0.6 * own + 0.4 * big);
        let brown = V(0.225, 0.170, 0.070) * (0.8 + 0.4 * own);
        let c1 = mix(green, brown, 0.80 * dry) * light.max(0.05) * 1.35;
        let h = 0.18 + 0.50 * cushion + 0.10 * id + 0.14 * mid + 0.13 * star + 0.05 * big - 0.08 * dry;
        Texel::new(c1, h, 0.96)
    })
}
/// Kurzer Rasen von oben. Abgenutzt = lückig, mit braunen Stellen
pub fn lawn(l: &Look) -> Surface {
    let (t, tone) = (l.tile(184), l.tone(0.085, 0.165, 0.032));
    Surface::new(l.px, 1.6, 0.060, |p| {
        let (big, mid) = (t.fbm(p, [3; 2], 5, 0.58, 1), t.fbm(p, [14; 2], 4, 0.6, 2));
        let (e, id) = crumbs(t, p, 24, 3);
        let thin = st(0.10, 0.55, big + 0.5 * mid + 0.55 * l.wear - 0.20);
        let dry = st(0.0, 0.50, t.fbm(p, [5; 2], 5, 0.6, 4) + 0.30 * thin) * (0.15 + 0.85 * l.wear);
        let (mut h, mut c) = (0.16 * e, loam(t, p, V(0.110, 0.080, 0.050), e, id) * 0.7);
        for k in 0..9 {
            strewn(t, p, 40, 10 + k, Vec2::new(0.92, 0.075), (0.0, 1.0), |b| {
                if b.id < 0.80 * thin {
                    return;
                }
                // Ein Halm steigt von der Wurzel zur Spitze an und biegt sich über
                let along = b.u * 0.5 + 0.5;
                let slim = 1.0 - along.powi(3);
                let up = 0.10 + 0.055 * k as f32 + 0.30 * b.more + 0.22 * along - 0.18 * along.powi(3);
                if b.v.abs() < slim && up > h {
                    let own = mix(tone * V(0.72, 0.80, 0.85), tone * V(1.45, 1.22, 1.15), b.more);
                    let own = mix(own, V(0.330, 0.265, 0.115), if b.id > 1.0 - 0.75 * dry { 0.85 } else { 0.12 * dry });
                    let lit = 0.30 + 0.55 * up + 0.30 * along - 0.12 * (b.v / slim.max(0.05)).abs();
                    (h, c) = (up, own * lit * (1.0 + 0.25 * mid + 0.15 * big) * 1.25);
                }
            });
        }
        Texel::new(c.max(Vec3::ZERO), h, 0.90)
    })
}

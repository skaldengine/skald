//! Holz, das verarbeitet ist: Dielen, Furnier, Lack, Spanplatte, Verkohltes. Fasern laufen im Bild von oben nach unten.
use crate::{Look, field::strewn, grid::bond, wood::grain};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Äste: Die Jahresringe weichen ihnen aus. `n`: Äste je Kachel und Richtung, höchstens. Liefert die ausgewichene
/// Stelle, wie sehr man auf dem Ast steht und seine Ringe
pub(super) fn knots(t: Tile, p: Vec2, n: i32, keep: f32, s: u32) -> (Vec2, f32, f32) {
    let q = t.warp(p, n * 4, 0.10 / n as f32, s);
    let (a, _, id) = t.cells(q, n, s + 1);
    let here = st(keep, keep + 0.02, id);
    let big = 0.06 + 0.08 * (id * 31.0 % 1.0);
    let push = st(big * 4.5, big, a) * here;
    let ring = ((a / big * 2.6).fract() - 0.5).abs() * 2.0;
    (p + Vec2::new(push * 0.10 / n as f32, 0.0), st(big, big * 0.82, a) * here, ring)
}
/// Dielen aus Kiefer, geölt: Äste, Fugen, in der Mitte abgelaufen
pub fn floorboards(l: &Look) -> Surface {
    let (t, tone) = (l.tile(151), l.tone(0.40, 0.225, 0.100));
    Surface::new(l.px, 2.0, 0.0050, |p| {
        let b = bond(Vec2::new(p.y, p.x), [1, 14], 0.0, 2.0);
        let k = b.rnd(1);
        // Jedes Brett ist woanders gestoßen
        let end = (p.y + b.rnd(2)).rem_euclid(1.0);
        let edge = (b.at.y.min(1.0 - b.at.y) * 2.0 / 14.0).min(end.min(1.0 - end) * 2.0);
        let wide = 0.0008 + 0.0022 * b.rnd(3) * (0.4 + l.wear);
        let gap = st(wide + 0.0010, wide, edge);
        // Auf jedem Brett sitzen die Äste anders
        let (q, knot, ring) = knots(t, p + Vec2::new(b.rnd(4), b.rnd(5)), 8, 0.72, 1);
        let (late, fibre, pore) = grain(t, q, 90, k);
        let own = tone * mix(V(0.82, 0.76, 0.70), V(1.16, 1.20, 1.25), b.rnd(6));
        let c = own * (1.14 - 0.36 * late + 0.14 * fibre - 0.20 * pore);
        let c = mix(c, tone * V(0.34, 0.22, 0.16) * (0.8 + 0.5 * ring), 0.9 * knot);
        // Wege: Das Öl ist weg, das Holz grau und rau, der Schmutz sitzt in den Fasern
        let walk = st(-0.20, 0.45, t.fbm(t.warp(p, 5, 0.05, 6), [4; 2], 6, 0.58, 7)) * l.wear;
        let c = mix(c, V(0.265, 0.225, 0.175) * (0.85 + 0.5 * fibre), 0.62 * walk);
        let dent = st(0.36, 0.55, t.fbm(p, [34; 2], 4, 0.5, 8)) * l.wear;
        let line = st(0.93, 0.99, t.ridge(p, [60, 3], 1, 0.5, 9)) * st(0.1, 0.4, t.fbm(p, [8; 2], 3, 0.6, 10)) * l.wear;
        // Zwei Schrauben an jedem Ende
        let d = Vec2::new((b.at.y - 0.5).abs() / 7.0 - 0.045, (end - 0.5).abs() * 2.0 - 0.975);
        let screw = st(0.0048, 0.0040, d.length());
        let c = mix(c, V(0.090, 0.082, 0.075), screw) * (1.0 - 0.18 * dent) * (1.0 - 0.85 * gap) * (1.0 - 0.25 * line);
        // Bretter schüsseln: Die Ränder stehen höher als die Mitte
        let cup = (b.at.y - 0.5).powi(2) * 0.5;
        let h = 0.62 + 0.14 * (b.rnd(7) - 0.5) + cup + 0.07 * late * walk + 0.04 * fibre + 0.05 * knot;
        let rough = 0.36 + 0.36 * walk + 0.08 * pore + 0.10 * dent;
        Texel::new(c, h - 0.65 * gap - 0.10 * dent - 0.06 * line - 0.08 * screw, rough + (0.9 - rough) * gap)
    })
}
/// Nussbaum, gespiegelt furniert und lackiert
pub fn veneer(l: &Look) -> Surface {
    let (t, tone) = (l.tile(152), l.tone(0.175, 0.088, 0.044));
    Surface::new(l.px, 1.2, 0.0004, |p| {
        // Vier Blätter, je zwei gespiegelt wie ein aufgeschlagenes Buch
        let x = p.x * 4.0;
        let (leaf, f) = (x.floor() as i32, x - x.floor());
        let side = if leaf & 1 == 0 { f } else { 1.0 - f };
        let q = Vec2::new(side * 0.25, p.y);
        let bow = 0.5 * t.fbm(q, [2, 1], 4, 0.5, 1) + 0.06 * t.fbm(q, [14, 3], 3, 0.5, 2);
        let rings = (q.x * 5.0 + bow * 3.2) * 6.0;
        let (ring, slow) = (rings - rings.floor(), t.fbm(q, [9, 2], 4, 0.6, 3));
        let late = st(0.15, 0.90, ring) * st(1.0, 0.94, ring);
        let (_, fibre, pore) = grain(t, q, 60, 0.0);
        // Querglanz, den man nur in geschnittenem Holz sieht
        let flame = t.fbm(t.warp(q, 6, 0.03, 4), [5, 26], 3, 0.55, 5);
        let c = tone * (1.18 - 0.42 * late + 0.36 * slow + 0.18 * flame + 0.12 * fibre) * (1.0 - 0.45 * pore);
        let seam = st(0.0018, 0.0006, f.min(1.0 - f) * 0.25);
        let s = st(0.94, 0.995, t.ridge(Vec2::new(p.x + p.y, p.y), [3, 70], 1, 0.5, 6))
            * st(0.15, 0.4, t.fbm(p, [6; 2], 3, 0.6, 7))
            * l.wear;
        let dull = st(-0.05, 0.50, t.fbm(p, [4; 2], 6, 0.6, 8)) * l.wear;
        let c = mix(c * (1.0 - 0.35 * seam), tone * 2.2, 0.35 * s);
        let h = 0.6 + 0.10 * t.fbm(p, [30; 2], 2, 0.5, 9) - 0.16 * pore - 0.30 * s - 0.20 * seam;
        Texel::new(c, h, 0.12 + 0.05 * pore + 0.26 * dull + 0.25 * s)
    })
}
/// Alter Lack auf Holz: in Schollen gerissen, an den Rändern aufgebogen, darunter eine ältere Farbe
pub fn wood_painted(l: &Look) -> Surface {
    let (t, tone) = (l.tile(153), l.tone(0.115, 0.215, 0.175));
    Surface::new(l.px, 1.2, 0.0042, |p| {
        let (late, fibre, pore) = grain(t, p, 44, 0.3);
        let q = t.warp(t.warp(p, 7, 0.022, 1), 34, 0.0040, 2);
        let ((a, b, id), (d, e, _)) = (t.cells(q, 26, 3), t.cells(q, 71, 4));
        let (big, mid) = (t.fbm(q, [4, 3], 6, 0.6, 5), t.fbm(p, [24, 9], 4, 0.6, 6));
        // Wo der Lack alt ist, reißt er, wo er gerissen ist, fällt er ab, Scholle für Scholle
        let age = big + 0.25 * mid + 0.66 * l.wear.powf(0.6);
        let torn = st(0.10, 0.45, age) * st(0.0, 0.15, l.wear);
        let crack = st(0.110, 0.030, b - a) * torn;
        let fine = st(0.10, 0.03, e - d) * st(0.25, 0.60, age) * torn;
        let gone = st(0.60, 0.63, age + 0.34 * (id - 0.5) + 0.10 * (0.4 - (b - a)));
        let below = st(0.46, 0.49, age + 0.30 * (id * 7.0 % 1.0 - 0.5));
        let curl = torn * st(0.30, 0.06, b - a) * (1.0 - gone);
        let old = V(0.42, 0.37, 0.275) * (1.0 + 0.16 * mid);
        let coat = mix(tone * (1.0 + 0.14 * big + 0.05 * fibre), old, below);
        let bare = V(0.240, 0.185, 0.130) * (1.12 - 0.34 * late + 0.36 * fibre) * (1.0 - 0.35 * pore);
        let line = crack.max(0.5 * fine) * (1.0 - gone);
        let c = mix(coat, bare, gone) * (1.0 - 0.68 * line);
        let film = 0.66 - 0.14 * below + 0.26 * curl + 0.03 * fibre + 0.03 * late - 0.36 * line;
        let wood = 0.26 + 0.09 * late + 0.07 * fibre - 0.10 * pore;
        Texel::new(c, film + (wood - film) * gone, 0.40 + 0.18 * below + 0.12 * torn + 0.28 * gone)
    })
}
/// Grobspanplatte: große Späne kreuz und quer, dazwischen Leim
pub fn osb(l: &Look) -> Surface {
    let (t, tone) = (l.tile(154), l.tone(0.50, 0.335, 0.165));
    Surface::new(l.px, 1.2, 0.0016, |p| {
        let fine = t.fbm(p, [160; 2], 3, 0.6, 1);
        let (mut h, mut c, mut gloss) = (0.18 + 0.05 * fine, tone * V(0.40, 0.32, 0.26), 0.0);
        for k in 0..6 {
            // Außen liegen die Späne eher längs
            strewn(t, p, 13, 10 + k, Vec2::new(0.70, 0.20), (0.25, 0.55), |b| {
                let ragged = 0.10 * t.fbm(p, [90; 2], 2, 0.6, 2);
                let (u, v) = (b.u.abs() + ragged, b.v.abs() + 1.6 * ragged);
                let up = 0.22 + 0.58 * b.more + 0.05 * b.v + 0.03 * b.u;
                if u < 0.92 && v < 0.90 && up > h {
                    // Fasern längs im Span: Seine eigenen Maße tragen sie
                    let own = Vec2::new(b.v * 0.030 + (b.id * 37.0).floor() / 37.0, b.u * 0.10 + b.more);
                    let (late, fibre) = (t.fbm(own, [70, 3], 3, 0.6, 3), t.fbm(own, [260, 9], 2, 0.6, 4));
                    let shade = mix(V(0.62, 0.54, 0.46), V(1.22, 1.22, 1.20), b.id);
                    let rim = st(0.90, 0.74, v) * st(0.92, 0.84, u);
                    let grown = 1.0 + 0.34 * late + 0.22 * fibre;
                    (h, c) = (up + 0.03 * fibre, tone * shade * grown * (0.62 + 0.38 * rim));
                    gloss = b.id * b.more;
                }
            });
        }
        // Feuchte: graue Ränder und gequollene Späne
        let wet = st(0.05, 0.45, t.fbm(p, [4; 2], 6, 0.6, 5)) * l.wear;
        let c = mix(c, V(0.215, 0.195, 0.165) * (0.8 + 0.6 * h), 0.7 * wet);
        Texel::new(c, h * (1.0 + 0.25 * wet) + 0.02 * fine, 0.72 - 0.20 * gloss * (1.0 - wet))
    })
}
/// Verkohltes Holz: schwarze Würfel mit seidigem Glanz, in den Rissen Asche
pub fn wood_charred(l: &Look) -> Surface {
    let (t, tone) = (l.tile(155), l.tone(0.020, 0.019, 0.020));
    Surface::new(l.px, 1.0, 0.022, |p| {
        let q = t.warp(t.warp(p, 5, 0.030, 1), 30, 0.0050, 2);
        // Längs reißt es in Bahnen, quer in Stücke
        let long = t.ridge(q, [11, 2], 3, 0.42, 3);
        let across = t.ridge(q + Vec2::new(0.0, 0.03 * t.fbm(p, [11, 2], 1, 0.5, 4)), [7, 17], 2, 0.40, 5);
        let (cut, thin) = (st(0.62, 0.94, long), st(0.55, 0.92, across));
        let (a, b, id) = t.cells(q, 19, 6);
        let small = st(0.12, 0.02, b - a);
        let crack = cut.max(0.85 * thin).max(0.45 * small);
        let (_, fibre, pore) = grain(t, p, 70, 0.6);
        let (big, fine) = (t.fbm(p, [4; 2], 5, 0.6, 7), t.fbm(p, [170; 2], 3, 0.6, 8));
        let ash = st(0.05, 0.50, big + 0.35 * fine + 0.30 * crack) * l.wear;
        // Wo es nicht durchgebrannt ist, schaut braunes Holz heraus
        let brown = st(0.16, 0.40, t.fbm(p, [5, 2], 6, 0.6, 9)) * (1.0 - 0.7 * l.wear);
        let c = tone * (0.9 + 0.6 * id + 0.5 * fibre + 0.4 * fine) * (1.0 - 0.5 * crack);
        let c = mix(c, V(0.095, 0.045, 0.022) * (1.0 + 0.6 * fibre), 0.8 * brown * (1.0 - crack));
        let c = mix(c, V(0.33, 0.32, 0.31) * (1.0 + 0.5 * fine), 0.62 * ash);
        let h = 0.62 + 0.18 * (id - 0.5) + 0.12 * big + 0.05 * fibre - 0.05 * pore - 0.52 * crack;
        Texel::new(c, h + 0.04 * ash, 0.46 + 0.14 * fine + 0.40 * ash + 0.20 * crack)
    })
}

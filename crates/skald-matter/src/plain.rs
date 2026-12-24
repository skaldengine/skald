//! Oberflächen für Modelle, die ihre Form selbst mitbringen: ein Balken, ein behauener Stein, ein Fels. Hier gibt es
//! keine Fugen, keine Bretter und keine Blöcke, sonst liefen sie quer durch das Teil.
use crate::{Look, timber::knots, wood::grain};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, mix, st};
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Balken vom Zimmermann: Sägespuren, Äste, Risse längs der Faser, außen vergraut
pub fn timber(l: &Look) -> Surface {
    let (t, tone) = (l.tile(221), l.tone(0.255, 0.155, 0.085));
    Surface::new(l.px, 1.2, 0.0045, |p| {
        let (q, knot, eye) = knots(t, p, 4, 0.72, 1);
        let (late, fibre, pore) = grain(t, q, 58, 0.4);
        let (big, mid) = (t.fbm(p, [5, 2], 5, 0.58, 5), t.fbm(p, [22, 6], 4, 0.6, 6));
        // Trockenrisse sind lang und laufen spitz aus
        let line = t.ridge(t.warp(q, 6, 0.006, 7), [17, 1], 3, 0.36, 8);
        let split = st(0.86, 0.97, line) * st(-0.10, 0.25, t.fbm(p, [9, 3], 3, 0.55, 9) + 0.35 * l.wear - 0.1);
        let saw = (p.y * 170.0 + 1.3 * t.fbm(p, [6, 2], 3, 0.5, 10)) * TAU;
        let saw = saw.sin() * st(0.05, 0.45, t.fbm(p, [4, 3], 3, 0.5, 11)) * (1.0 - 0.7 * l.wear);
        let grey = st(-0.45, 0.45, big + 0.4 * mid + 1.1 * l.wear - 0.65);
        let fresh = tone * (1.16 - 0.40 * late + 0.22 * fibre + 0.10 * mid);
        let old = V(0.205, 0.180, 0.152) * (1.12 - 0.26 * late + 0.42 * fibre + 0.12 * mid);
        let c = mix(fresh, old, 0.85 * grey) * (1.0 - 0.42 * pore);
        let c = mix(c, tone * V(0.44, 0.36, 0.30) * (0.8 + 0.5 * eye), 0.85 * knot) * (1.0 - 0.82 * split);
        // Das weiche Holz zwischen den späten Ringen wäscht der Regen aus
        let h = 0.60 + 0.16 * late * grey + 0.09 * fibre - 0.10 * pore + 0.04 * saw + 0.08 * mid + 0.10 * knot;
        Texel::new(c, h - 0.52 * split, 0.72 + 0.14 * grey + 0.06 * pore - 0.10 * knot)
    })
}
/// Werkstein: Hiebe des Meißels in wechselnder Richtung, dazwischen Ausbrüche und Poren
pub fn stone_hewn(l: &Look) -> Surface {
    let (t, tone) = (l.tile(222), l.tone(0.305, 0.285, 0.250));
    Surface::new(l.px, 1.6, 0.0110, |p| {
        let q = t.warp(t.warp(p, 6, 0.020, 1), 40, 0.0030, 2);
        let (big, mid) = (t.fbm(p, [3; 2], 5, 0.58, 3), t.fbm(p, [19; 2], 5, 0.62, 4));
        let fine = t.fbm(p, [210; 2], 3, 0.62, 5);
        // Jede Handbreit hat der Steinmetz den Meißel neu angesetzt. Ganze Zahlen, damit die Hiebe kacheln
        let (a, b, id) = t.cells(q, 9, 6);
        let way = [Vec2::new(46.0, 21.0), Vec2::new(-39.0, 30.0), Vec2::new(50.0, -8.0), Vec2::new(27.0, 44.0)];
        let stroke = (q.dot(way[(id * 3.999) as usize]) + 0.35 * mid).rem_euclid(1.0);
        let deep = st(-0.35, 0.30, t.fbm(p, [7; 2], 4, 0.6, 7)) * (1.0 - 0.65 * l.wear);
        let cut = (1.0 - (2.0 * stroke - 1.0).powi(2)) * deep * st(0.0, 0.10, b - a);
        let (d, _, k) = t.cells(p, 88, 8);
        let hole = st(0.32, 0.14, d) * st(0.70, 0.76, k + 0.22 * big);
        let flake = st(0.12, 0.20, t.fbm(q, [8; 2], 5, 0.6, 9) + 0.22 * l.wear - 0.16);
        let vein = st(0.90, 0.985, t.ridge(q, [4; 2], 4, 0.45, 10));
        let c = tone * (1.0 + 0.20 * big + 0.22 * mid + 0.20 * fine + 0.10 * (id - 0.5));
        let c = mix(c, c * V(1.14, 0.98, 0.80), st(0.0, 0.5, t.fbm(p, [4; 2], 5, 0.6, 11)));
        let c = mix(c, tone * V(1.42, 1.45, 1.48), 0.45 * vein) * (1.0 - 0.50 * hole) * (1.0 + 0.12 * flake);
        let h = 0.52 + 0.20 * big + 0.16 * mid + 0.05 * fine - 0.17 * cut - 0.20 * flake - 0.24 * hole;
        Texel::new(c, h, 0.86 + 0.05 * fine - 0.10 * vein)
    })
}
/// Gewachsener Fels: Bruchflächen, Klüfte und Bänder, überall Korn
pub fn rock_face(l: &Look) -> Surface {
    let (t, tone) = (l.tile(223), l.tone(0.235, 0.225, 0.210));
    Surface::new(l.px, 2.6, 0.0550, |p| {
        let q = t.warp(t.warp(p, 4, 0.050, 1), 22, 0.0080, 2);
        let ((a, b, id), (c, d, k)) = (t.cells(q, 6, 3), t.cells(q + 0.017, 17, 4));
        let (big, mid) = (t.fbm(p, [3; 2], 6, 0.60, 5), t.fbm(q, [16; 2], 6, 0.62, 6));
        let fine = t.fbm(p, [230; 2], 3, 0.62, 7);
        // Jede Bruchfläche ist anders geneigt: ihr Zufall kippt sie
        let (r, s) = ((id * 53.0).fract() - 0.5, (id * 91.0).fract() - 0.5);
        let slope = r * a * 0.9 + s * (a * a) + 0.35 * (k - 0.5);
        let joint = st(0.050, 0.006, b - a) * st(-0.35, 0.15, t.fbm(p, [5; 2], 4, 0.6, 8));
        let hair = st(0.030, 0.0, d - c) * st(0.0, 0.35, t.fbm(p, [6; 2], 4, 0.6, 9) + 0.25 * l.wear);
        let band = t.fbm(q + Vec2::new(0.0, 0.05 * big), [3, 30], 4, 0.55, 10);
        let rust = st(0.12, 0.50, t.fbm(q, [5, 4], 5, 0.62, 11)) * (0.35 + 0.65 * l.wear);
        let lichen =
            st(0.60, 0.68, t.fbm(p, [30; 2], 4, 0.6, 12) + 0.75 * t.fbm(p, [4; 2], 4, 0.6, 13) + 0.30 * l.wear);
        let col = tone * (1.0 + 0.24 * big + 0.24 * mid + 0.22 * fine + 0.22 * band + 0.20 * (id - 0.5));
        let col = mix(col, tone * V(1.45, 1.00, 0.62) * (1.0 + 0.3 * mid), 0.45 * rust);
        let col = mix(col, V(0.42, 0.43, 0.36) * (1.0 + 0.4 * fine), 0.65 * lichen);
        let col = col * (1.0 - 0.60 * joint) * (1.0 - 0.38 * hair);
        let h = 0.50 + 0.30 * slope + 0.22 * big + 0.20 * mid + 0.05 * band + 0.035 * fine;
        Texel::new(col, h - 0.30 * joint - 0.10 * hair + 0.02 * lichen, 0.88 + 0.05 * fine - 0.05 * band)
    })
}
/// Schnitt quer durch einen Stamm: ein Bild für eine Scheibe, Jahresringe um die Mitte, außen Rinde bis in die Ecken
pub fn log_end(l: &Look) -> Surface {
    let (t, tone) = (l.tile(224), l.tone(0.375, 0.235, 0.130));
    Surface::new(l.px, 1.0, 0.0090, |p| {
        let v = p - Vec2::new(0.485, 0.510);
        let round = v.normalize_or(Vec2::X);
        // Um den Kreis herum gelesen, kennt das Rauschen keine Naht
        let bow = t.fbm(Vec2::splat(0.5) + round * 0.21, [4; 2], 4, 0.55, 1);
        let r = v.length() * (1.0 + 0.10 * bow) + 0.004 * t.fbm(p, [26; 2], 3, 0.5, 2);
        // Gute Jahre, schlechte Jahre
        let year = r * 74.0 + 1.6 * t.fbm(Vec2::new(r * 0.9, 0.5), [9, 2], 2, 0.5, 3);
        let ring = year.rem_euclid(1.0);
        let late = st(0.35, 0.90, ring) * st(1.0, 0.94, ring);
        let turn = v.y.atan2(v.x) / TAU + 0.5;
        // Trocknungsrisse laufen von innen nach außen, jeder verschieden weit
        let ray = turn * 11.0 + 0.10 * bow;
        let own = skald_asset::make::rnd((ray.floor() as i32).rem_euclid(11), 5, l.seed);
        let off = (ray.rem_euclid(1.0) - 0.5 - 0.5 * (own - 0.5)).abs() * r;
        let reach = st(0.10 + 0.34 * own, 0.04 + 0.30 * own, (r - 0.20).abs()) * st(0.25, 0.55, own + 0.5 * l.wear);
        let split = st(0.030, 0.010, off) * reach;
        let (mid, fine) = (t.fbm(p, [9; 2], 5, 0.6, 4), t.fbm(p, [190; 2], 3, 0.62, 5));
        let saw = (p.dot(Vec2::new(61.0, 24.0)) + 0.8 * mid) * TAU;
        let heart = st(0.34, 0.14, r + 0.03 * mid);
        let grey = st(-0.30, 0.50, mid + 0.9 * l.wear - 0.35);
        let wood = mix(tone * V(1.18, 1.22, 1.26), tone * V(0.86, 0.70, 0.56), heart) * (1.08 - 0.36 * late);
        let old = V(0.215, 0.190, 0.160) * (1.08 - 0.30 * late);
        let c = mix(wood, old, 0.75 * grey) * (1.0 + 0.14 * fine + 0.10 * mid) * (1.0 - 0.85 * split);
        let h = 0.55 + 0.07 * late + 0.03 * saw.sin() * (1.0 - l.wear) + 0.05 * fine + 0.10 * mid - 0.50 * split;
        // Rinde: außen herum und in den Ecken überall gleich, so passt auch dieses Bild an sich selbst
        let bark = st(0.440, 0.448, r);
        let gap = st(0.012, 0.004, (r - 0.443).abs());
        let rough = t.billow(p, [34; 2], 4, 0.6, 6);
        let skin = V(0.115, 0.085, 0.060) * (1.0 + 0.7 * rough + 0.25 * fine);
        let (c, h) = (mix(c, skin, bark) * (1.0 - 0.5 * gap), h + (0.62 + 0.35 * rough - h) * bark - 0.20 * gap);
        Texel::new(c, h, 0.80 + 0.12 * bark + 0.05 * fine)
    })
}

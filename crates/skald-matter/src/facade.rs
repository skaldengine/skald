//! Verputzt, verkleidet, gegossen: Wände, denen man das Wetter ansieht.
use crate::{
    Look,
    field::strewn,
    grid::bond,
    wall::{cast, render},
    wood::grain,
};
use glam::{Vec2, Vec3};
use skald_asset::make::{Surface, Texel, Tile, mix, rnd, st};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Putz mit Rissen: lange durch die ganze Wand, feine nur dort, wo er hohl liegt
pub fn plaster_cracked(l: &Look) -> Surface {
    let (t, tone) = (l.tile(111), l.tone(0.58, 0.53, 0.44));
    Surface::new(l.px, 3.0, 0.012, |p| {
        let c = render(t, p, l, tone);
        let q = t.warp(t.warp(p, 4, 0.045, 1), 24, 0.006, 2);
        let ((a, b, _), (d, e, _)) = (t.cells(q, 5, 3), t.cells(t.warp(q, 11, 0.012, 4), 19, 5));
        // Ein Riss ist nicht überall offen, und nicht überall gleich weit
        let open = st(0.10 - 0.55 * l.wear, 0.32 - 0.55 * l.wear, t.fbm(p, [7; 2], 4, 0.55, 6));
        let wide = 0.007 + 0.014 * st(-0.2, 0.5, t.fbm(p, [13; 2], 3, 0.5, 7));
        let long = st(wide, wide * 0.3, b - a) * open;
        let weak = st(0.45 - 0.5 * l.wear, 0.75 - 0.5 * l.wear, t.fbm(p, [3; 2], 5, 0.6, 8) + 0.2 * open);
        let hair = st(0.050, 0.012, e - d) * weak;
        // Wo sich Risse treffen, bröckelt eine Ecke ab
        let gone = st(0.10, 0.07, b - a + 0.16 * t.fbm(p, [34; 2], 4, 0.6, 9) + 0.10 * (1.0 - weak)) * open * weak;
        let crack = long.max(0.7 * hair);
        // Neben dem Riss steht der Putz ein wenig ab, und Wasser zieht einen Hof
        let lip = st(0.16, 0.02, b - a) * open;
        let base = V(0.33, 0.31, 0.28) * (1.0 + 0.25 * t.fbm(p, [120; 2], 3, 0.6, 10));
        let col = mix(c.col * (1.0 - 0.20 * lip * l.wear), base, gone) * (1.0 - 0.72 * crack);
        Texel::new(col, c.h + 0.10 * lip - 0.35 * gone - 0.40 * crack, c.rough)
    })
}
/// Rauputz mit eingeworfenen Kieseln
pub fn roughcast(l: &Look) -> Surface {
    let (t, tone) = (l.tile(112), l.tone(0.50, 0.47, 0.41));
    Surface::new(l.px, 1.6, 0.013, |p| {
        let fine = t.fbm(p, [150; 2], 3, 0.6, 1);
        let lost = st(0.42, 0.62, t.fbm(t.warp(p, 9, 0.02, 2), [6; 2], 5, 0.6, 3) + 0.35 * l.wear);
        let (mut h, mut c) = (0.16 + 0.06 * fine, tone * 0.82);
        for (k, (n, keep, big)) in [(190, 0.15, 0.40), (128, 0.30, 0.62), (84, 0.62, 0.90)].into_iter().enumerate() {
            let (a, _, id) = t.cells(p + 0.019 * k as f32, n, 10 + k as u32);
            let round = (1.0 - (a * 1.55).powi(2)).max(0.0).sqrt();
            let up = 0.14 + big * round * (0.7 + 0.3 * (id * 31.0 % 1.0));
            if id > keep + 0.4 * lost && round > 0.0 && up > h {
                (h, c) = (up, tone * (0.84 + 0.30 * (id * 57.0 % 1.0)) * (0.70 + 0.35 * round));
            }
        }
        Texel::new(mix(c, V(0.30, 0.28, 0.25), 0.55 * lost), h, 0.94)
    })
}
/// Woran etwas rostet oder tropft: `n` mal `n` mögliche Stellen, `keep` davon gibt es. Liefert, wie sehr man auf der
/// Stelle selbst steht, und auf ihrer Fahne. `long`: Länge der Fahne in Kachelkanten, unter 1 / n
fn drip(t: Tile, p: Vec2, n: i32, keep: f32, long: f32, s: u32) -> (f32, f32) {
    let q = p * n as f32;
    let (cx, cy) = (q.x.floor() as i32, q.y.floor() as i32);
    let s = t.0.wrapping_mul(131).wrapping_add(s * 17);
    let wob = 0.05 * t.fbm(p, [n * 3; 2], 3, 0.5, 91);
    let (mut spot, mut run) = (0.0f32, 0.0f32);
    for j in cy - 2..=cy {
        for i in cx - 1..=cx + 1 {
            let r = |k: u32| rnd(i.rem_euclid(n), j.rem_euclid(n), s.wrapping_add(k));
            if r(2) > keep {
                continue;
            }
            let d = q - Vec2::new(i as f32 + 0.2 + 0.6 * r(0), j as f32 + 0.2 + 0.6 * r(1));
            let far = long * n as f32 * (0.4 + 0.6 * r(3));
            spot = spot.max(st(0.050, 0.020, d.length() + 0.4 * wob));
            if d.y > 0.0 {
                let side = (d.x + wob * (d.y * 3.0).min(1.0)).abs();
                run = run.max(st(0.055 + 0.05 * r(4), 0.0, side) * st(far, 0.0, d.y));
            }
        }
    }
    (spot, run)
}
/// Beton, an dem seit Jahren Wasser herabläuft: dunkle Bahnen, Kalk, Rost von der Bewehrung
pub fn concrete_stained(l: &Look) -> Surface {
    let (t, tone) = (l.tile(113), l.tone(0.37, 0.36, 0.34));
    Surface::new(l.px, 3.0, 0.012, |p| {
        let c = cast(t, p, l, tone, 3.0);
        // Anderthalb Meter hoch gegossen, in der Naht sammelt sich das Wasser
        let y = p.y * 2.0 + 0.012 * t.fbm(p, [5, 1], 3, 0.5, 2);
        let below = y.rem_euclid(1.0);
        let seam = st(0.0035, 0.0015, below.min(1.0 - below));
        let bands = t.fbm(p, [24, 1], 5, 0.62, 3) + 0.35 * t.fbm(p, [90, 3], 3, 0.6, 4);
        let reach = 0.55 + 0.9 * t.fbm(p, [15, 1], 3, 0.5, 5);
        let wet = st(-0.05, 0.40, bands) * st(1.0, 0.0, below / reach.max(0.12)) * l.wear.sqrt();
        let lime = st(0.18, 0.45, t.fbm(p, [36, 2], 4, 0.6, 6)) * st(0.55, 0.0, below / reach.max(0.12)) * l.wear;
        let (iron, rust) = drip(t, p, 6, 0.10 + 0.35 * l.wear, 0.15, 7);
        let grain = 1.0 + 0.3 * t.fbm(p, [130; 2], 3, 0.6, 8);
        let mut col = c.col * (1.0 - 0.52 * wet);
        col = mix(col, V(0.56, 0.55, 0.52) * grain, 0.70 * lime);
        col = mix(col, col * V(1.05, 0.62, 0.36) + V(0.045, 0.016, 0.004), 0.75 * rust * l.wear.sqrt());
        col = mix(col, V(0.13, 0.050, 0.020) * grain, iron) * (1.0 - 0.45 * seam);
        // Kalk trägt auf, abgeplatzter Beton über dem Eisen fehlt
        let h = c.h + 0.10 * lime - 0.30 * seam - 0.22 * iron;
        Texel::new(col, h, c.rough + 0.08 * lime - 0.10 * wet)
    })
}
/// Klinker: hart gebrannt, von Rot bis Blauschwarz, manche fast glasig, die Fuge liegt zurück
pub fn clinker(l: &Look) -> Surface {
    let (t, tone) = (l.tile(114), l.tone(0.165, 0.062, 0.043));
    Surface::new(l.px, 1.44, 0.013, |p| {
        let b = bond(t.warp(p, 7, 0.0018, 1), [6, 24], 0.25, 1.44);
        let (mid, fine) = (t.fbm(p, [30; 2], 4, 0.6, 2), t.fbm(p, [130; 2], 3, 0.6, 3));
        let chip = st(0.28, 0.45, t.fbm(p, [26; 2], 4, 0.6, 4)) * l.wear;
        let on = st(0.0045, 0.0080, b.edge + 0.0012 * fine - 0.005 * chip);
        // Das Feuer kam von einer Seite: Jeder Stein ist an einem Ende dunkler
        let end = if b.rnd(1) > 0.5 { b.at.x } else { 1.0 - b.at.x };
        let burnt = (st(0.35, 0.95, b.rnd(2)) + 0.8 * st(0.35, 1.0, end + 0.5 * mid) * b.rnd(3)).min(1.0);
        let c = mix(tone * V(1.45, 1.35, 1.25), tone * V(0.30, 0.50, 0.85), burnt) * (1.0 + 0.30 * mid + 0.18 * fine);
        let glass = st(0.62, 0.95, burnt * (0.6 + 0.4 * b.rnd(4)) + 0.25 * mid);
        // Falten vom Strangziehen laufen längs
        let drag = t.fbm(p, [9, 170], 3, 0.6, 5);
        let sand = t.fbm(p, [170; 2], 2, 0.6, 6);
        let joint = V(0.215, 0.205, 0.190) * (1.0 + 0.35 * sand);
        let tilt = (b.at - 0.5).dot(Vec2::new(b.rnd(5) - 0.5, b.rnd(6) - 0.5));
        let h = 0.74 + 0.12 * (b.rnd(7) - 0.5) + 0.08 * tilt + 0.06 * drag + 0.05 * mid - 0.20 * chip;
        let low = 0.22 + 0.06 * sand;
        Texel::new(mix(joint, c, on), low + (h - low) * on, 0.92 - on * (0.12 + 0.42 * glass))
    })
}
/// Holzverschalung: Bretter waagerecht übereinander, die Farbe blättert
pub fn clapboard(l: &Look) -> Surface {
    let (t, tone) = (l.tile(115), l.tone(0.50, 0.54, 0.51));
    Surface::new(l.px, 1.6, 0.018, |p| {
        let b = bond(p, [1, 10], 0.0, 1.6);
        let k = b.rnd(1);
        let (late, fibre, pore) = grain(t, Vec2::new(p.y, p.x), 60, k);
        let joint = (p.x + b.rnd(2)).rem_euclid(1.0);
        let butt = st(0.0022, 0.0010, joint.min(1.0 - joint) * 1.6);
        // Unten am Brett steht das Wasser, dort geht die Farbe zuerst
        let weak = t.fbm(t.warp(p, 15, 0.006, 3), [6, 22], 6, 0.6, 4) + 0.22 * fibre + 0.30 * (b.at.y - 0.6) + 0.25 * k;
        let cut = 0.70 - 0.62 * l.wear.powf(0.6);
        let gone = st(cut, cut + 0.018, weak).max(butt);
        let curl = st(cut - 0.07, cut, weak) * (1.0 - gone);
        let old = V(0.250, 0.225, 0.195) * (0.75 + 0.4 * b.rnd(3)) * (1.1 - 0.25 * late + 0.35 * fibre);
        let coat = tone * (0.92 + 0.10 * b.rnd(4)) * (1.0 + 0.05 * fibre - 0.06 * late);
        let col = mix(coat, old * (1.0 - 0.4 * pore), gone);
        // Jedes Brett liegt mit der Unterkante auf dem nächsten
        let lap = 0.14 + 0.70 * b.at.y + 0.05 * (b.rnd(5) - 0.5);
        let shadow = 1.0 - 0.45 * st(0.05, 0.0, b.at.y);
        let h = lap - 0.022 * gone * (1.0 + 0.8 * late) + 0.030 * curl + 0.012 * fibre - 0.12 * butt;
        Texel::new(col * shadow * (1.0 - 0.6 * butt), h, 0.46 + 0.40 * gone + 0.10 * curl)
    })
}
/// Lehmputz, mit der Hand verstrichen, Stroh schaut heraus
pub fn adobe(l: &Look) -> Surface {
    let (t, tone) = (l.tile(116), l.tone(0.40, 0.270, 0.165));
    Surface::new(l.px, 2.4, 0.024, |p| {
        let q = t.warp(p, 5, 0.06, 1);
        // Züge der Hand, ihre Richtung wechselt von Stelle zu Stelle
        let (sweep, other) = (t.fbm(q, [6, 26], 3, 0.5, 2), t.fbm(q, [24, 7], 3, 0.5, 3));
        let turn = st(-0.15, 0.15, t.fbm(p, [4; 2], 3, 0.5, 4));
        let hand = sweep * turn + other * (1.0 - turn);
        let (big, fine) = (t.fbm(p, [3; 2], 4, 0.55, 5), t.fbm(p, [150; 2], 3, 0.6, 6));
        let (a, b, _) = t.cells(t.warp(q, 17, 0.008, 7), 13, 8);
        let crack = st(0.045, 0.012, b - a) * st(0.35 - 0.6 * l.wear, 0.60 - 0.6 * l.wear, t.fbm(p, [6; 2], 4, 0.6, 9));
        let mut h = 0.50 + 0.22 * big + 0.20 * hand + 0.04 * fine - 0.35 * crack;
        let mut c = tone * (1.0 + 0.16 * hand + 0.14 * fine + 0.16 * big) * (1.0 - 0.55 * crack);
        for k in 0..2 {
            strewn(t, p, 26, 20 + k, Vec2::new(0.42, 0.022), (0.0, 1.0), |s| {
                if s.id > 0.45 {
                    let round = (1.0 - s.v * s.v).sqrt() * (1.0 - s.u.abs().powi(4));
                    h += 0.05 * round;
                    c = mix(c, V(0.52, 0.40, 0.21) * (0.7 + 0.5 * s.more), 0.75 * round);
                }
            });
        }
        Texel::new(c, h, 0.95)
    })
}

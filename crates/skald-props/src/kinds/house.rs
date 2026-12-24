//! Gebäude zum Hineingehen: Blockhütte, runder Turm, Ruine. Der Eingang liegt bei −z.
use super::masonry::{courses, spans};
use crate::{
    cut::Cut,
    kit::{Kit, Solid, row, times},
};
use glam::{Affine3A, Quat, Vec3};
use skald_asset::make::{fbm, st};
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Offen gelassene Rechtecke einer Wand: Mitte in x, halbe Breite, unten, oben
type Holes = [(f32, f32, f32, f32)];

/// Wand aus liegenden Stämmen an x entlang. `over`: so weit stehen sie an den Ecken über
fn logs(k: &mut Kit, half: f32, over: f32, y: (f32, f32), r: f32, holes: &Holes) {
    let n = times(y.1 - y.0, r * 1.84);
    let step = (y.1 - y.0) / n as f32;
    for j in 0..n {
        let mid = y.0 + (j as f32 + 0.5) * step;
        let open = |x: f32| holes.iter().any(|h| (x - h.0).abs() < h.1 && mid > h.2 && mid < h.3);
        for (a, b) in spans(half, |x| !open(x)) {
            let (a, b) = (if a < -half + 0.01 { a - over } else { a }, if b > half - 0.01 { b + over } else { b });
            let (ra, rb, dz) = (k.vary(r, 0.10), k.vary(r, 0.10), k.s() * 0.015);
            let c = k.wood().rough(0.006 + 0.008 * k.wear).round(0.01).cell(k.cell.min(0.13));
            k.rod(
                "timber",
                &[(V(a, mid, dz), ra), (V((a + b) * 0.5, mid, -dz), (ra + rb) * 0.5), (V(b, mid, dz), rb)],
                c,
            );
            // Lehm zwischen den Stämmen
            let clay = k.stone().moss(0.0).cell(0.2);
            k.bar("plaster", V((a + b) * 0.5, mid, 0.0), V((b - a) * 0.5 - 0.02, step * 0.5, r * 0.55), clay);
        }
    }
}
/// Rahmen um ein Loch in einer Wand
fn trim(k: &mut Kit, h: (f32, f32, f32, f32), deep: f32, sill: bool) {
    let (c, (x, half, lo, hi)) = (k.wood(), h);
    for s in [-1.0, 1.0] {
        k.bar("timber", V(x + s * (half + 0.03), (lo + hi) * 0.5, 0.0), V(0.045, (hi - lo) * 0.5 + 0.02, deep), c);
    }
    k.bar("timber", V(x, hi + 0.04, 0.0), V(half + 0.10, 0.055, deep + 0.012), c);
    if sill {
        k.bar("timber", V(x, lo - 0.035, 0.0), V(half + 0.10, 0.04, deep + 0.03), c);
    }
}
/// Blockhütte mit Reetdach und einem Kamin. In die Öffnung vorne passt die Tür `door`
pub fn hut(k: &mut Kit) {
    let (h, r) = (k.size * 0.5, 0.105);
    // Das Dach steht ringsum einen halben Meter über
    let (x, z, eave) = (h.x - 0.45, h.z - 0.55, (k.size.y * 0.56).max(2.35));
    let rise = k.size.y - eave - 0.12;
    let floor = 0.14;
    let door = (-x * 0.35, 0.5, 0.0, floor + 2.12);
    let front = [door, (x * 0.52, 0.42, 1.05, 1.95)];
    let back = [(0.0, 0.42, 1.05, 1.95)];
    k.moved(V(0.0, 0.0, -z), |k| {
        logs(k, x, 0.22, (0.05, eave), r, &front);
        trim(k, door, r + 0.02, false);
        trim(k, front[1], r + 0.02, true);
    });
    k.moved(V(0.0, 0.0, z), |k| {
        logs(k, x, 0.22, (0.05, eave), r, &back);
        trim(k, back[0], r + 0.02, true);
    });
    for s in [-1.0, 1.0] {
        k.moved(V(s * x, 0.0, 0.0), |k| k.turned(90.0, |k| gable(k, z, eave, rise, r)));
    }
    let (c, stone) = (k.wood(), k.stone());
    for (at, half) in [
        (V(0.0, 0.0, -z), V(x + 0.12, 0.10, 0.16)),
        (V(0.0, 0.0, z), V(x + 0.12, 0.10, 0.16)),
        (V(-x, 0.0, 0.0), V(0.16, 0.10, z + 0.12)),
        (V(x, 0.0, 0.0), V(0.16, 0.10, z + 0.12)),
    ] {
        k.bar("stone", at - V(0.0, 0.05, 0.0), half, stone);
    }
    let boards = times(z * 2.0, 0.21);
    for at in row(boards, z) {
        let turn = k.lean(0.2);
        k.tilt("timber", V(0.0, floor - 0.02, at), V(x, 0.02, z / boards as f32 - 0.002), turn, c);
    }
    k.bar("stone", V(door.0, 0.045, -z - 0.36), V(0.62, 0.05, 0.24), stone);
    roof(k, x + 0.42, z, eave, rise);
    let (cx, cz) = (x * 0.55, z + 0.30);
    k.moved(V(cx, 0.0, cz), |k| {
        let top = eave + rise * 0.85 + 0.75;
        courses(k, 0.42, 0.30, (0.0, eave * 0.6), 0.22, |_, _| true);
        courses(k, 0.30, 0.24, (eave * 0.6, top), 0.2, |_, _| true);
        k.bar("stone", V(0.0, top + 0.03, 0.0), V(0.36, 0.05, 0.30), stone);
    });
    k.solid(Solid::Mesh);
}
/// Seitenwand mit Giebel
fn gable(k: &mut Kit, z: f32, eave: f32, rise: f32, r: f32) {
    logs(k, z, 0.22, (0.05, eave), r, &[]);
    let n = times(rise, r * 1.84);
    for j in 0..n {
        // Nach oben kürzer, dem Dach nach
        let t = (j as f32 + 0.5) / n as f32;
        let half = z * (1.0 - t);
        if half > 0.12 {
            let step = rise / n as f32;
            logs(k, half, 0.0, (eave + j as f32 * step, eave + (j + 1) as f32 * step), r, &[]);
        }
    }
}
/// Reetdach mit First an x entlang, darunter Sparren
fn roof(k: &mut Kit, x: f32, z: f32, eave: f32, rise: f32) {
    let (seed, wood) = (k.seed(), k.wood());
    let a = rise.atan2(z);
    let (over, thick) = (0.55, 0.13);
    let long = (z + over) / a.cos();
    let reed = Cut { round: 0.09, rough: 0.035, chip: 0.05, grain: false, ..k.stone() };
    for s in [-1.0, 1.0] {
        let turn = Quat::from_rotation_x(s * a);
        let at = V(0.0, eave + rise, 0.0) + turn * V(0.0, thick + 0.05, s * long * 0.5);
        k.body("reed_roof", V(x, thick, long * 0.5 + 0.02), reed, Affine3A::from_rotation_translation(turn, at), |p| {
            // Zur Traufe hin dicker, der First sinkt mit den Jahren ein
            let t = (s * p.z / long + 0.5).clamp(0.0, 1.0);
            let sag = 0.10 * (1.0 - (p.x / x).powi(2)) * (1.0 - t);
            V(p.x, p.y * (0.85 + 0.35 * t) - sag + 0.03 * fbm(p.x * 0.8, p.z * 0.8 + s * 7.0, 3, seed), p.z)
        });
        let n = times(x * 2.0 - 0.8, 0.95);
        for i in 0..=n {
            let at = (x - 0.4) * (2.0 * i as f32 / n as f32 - 1.0);
            let (top, foot) =
                (V(at, eave + rise - 0.04, 0.0), V(at, eave + rise, 0.0) + turn * V(0.0, -0.04, s * (long - 0.12)));
            k.beam("timber", top, foot, 0.09, 0.11, wood);
        }
    }
    let ridge = reed.round(0.10);
    k.body("reed_roof", V(x + 0.03, 0.12, 0.34), ridge, Affine3A::IDENTITY, |p| {
        let sag = 0.10 * (1.0 - (p.x / x).powi(2));
        V(p.x, eave + rise + 0.23 + p.y - p.z.abs() * a.tan() * 0.9 - sag, p.z)
    });
    k.beam("timber", V(-x + 0.1, eave + rise - 0.08, 0.0), V(x - 0.1, eave + rise - 0.08, 0.0), 0.10, 0.12, wood);
}

/// Quader in einer runden Mauer: Winkel und halber Winkel, Halbmesser innen und außen, unten und oben
fn block(k: &mut Kit, a: f32, each: f32, r: (f32, f32), y: (f32, f32)) {
    let (c, dr) = (k.stone().tight(2.2, 2.2, 2.2), k.s() * 0.02);
    let (mid, half) = ((r.0 + r.1) * 0.5 + dr, V(each * r.1 - 0.002, (y.1 - y.0) * 0.5 - 0.002, (r.1 - r.0) * 0.5));
    k.body("stone", half, c, Affine3A::IDENTITY, |p| {
        let ((s, co), at) = ((a + p.x / r.1).sin_cos(), mid + p.z);
        V(s * at, (y.0 + y.1) * 0.5 + p.y, co * at)
    });
}
/// Runder Wehrturm: Tor, Schießscharten, Wendeltreppe an der Wand, Plattform mit Zinnen
pub fn tower(k: &mut Kit) {
    let (out, c) = (k.size.x * 0.5 - 0.05, k.stone());
    let wall = (out * 0.24).clamp(0.35, 0.7);
    let (inner, top) = (out - wall, k.size.y - 0.95);
    let rows = times(top, 0.44);
    let high = top / rows as f32;
    let gate = (0.62 / out).min(0.8);
    for j in 0..rows {
        let (lo, hi) = (j as f32 * high, (j + 1) as f32 * high);
        // Das Tor liegt bei −z, also bei 180 Grad. Jede dritte Lage hat Scharten
        let from = if hi < 2.35 { gate } else { 0.0 };
        let arc = TAU - 2.0 * from;
        let n = times(arc * out, 0.85);
        let shift = if from > 0.0 { 0.0 } else { (j % 2) as f32 * 0.5 };
        for i in 0..n {
            let a = PI + from + arc * (i as f32 + 0.5 + shift) / n as f32;
            let slit = j > 5
                && j % 6 < 2
                && (0..3).any(|q| {
                    let d = (a - 0.6 - q as f32 * TAU / 3.0).rem_euclid(TAU);
                    d.min(TAU - d) < PI / n as f32
                });
            let each = PI / n as f32 * arc / TAU;
            if slit {
                // Zwei schmale Steine lassen eine Scharte frei
                let half = each * 0.40;
                block(k, a - each + half, half, (inner, out), (lo, hi));
                block(k, a + each - half, half, (inner, out), (lo, hi));
            } else {
                block(k, a, each, (inner, out), (lo, hi));
            }
        }
    }
    // Sockel, Kranz und Zinnen stehen vor
    let n = times(TAU * out, 0.95);
    for i in 0..n {
        let a = PI + TAU * (i as f32 + 0.5) / n as f32;
        if (a - PI).min(TAU + PI - a) > gate + PI / n as f32 {
            block(k, a, PI / n as f32, (out - 0.1, out + 0.05), (0.0, 0.4));
        }
        block(k, a, PI / n as f32, (inner, out + 0.05), (top, top + 0.2));
        let merlon = if i % 2 == 0 { 0.75 } else { 0.32 };
        block(k, a, PI / n as f32, (out - 0.33, out + 0.03), (top + 0.2, top + 0.2 + merlon));
    }
    // Sturz und Wangen des Tors
    for s in [-1.0, 1.0] {
        let x = s * (out * gate.sin() - 0.10);
        k.bar("stone", V(x, 1.05, -out * gate.cos() + wall * 0.35), V(0.13, 1.05, wall * 0.62), c);
    }
    let lintel = V(0.0, 2.2, -out * gate.cos() + wall * 0.35);
    k.bar("stone", lintel, V(out * gate.sin() + 0.12, 0.15, wall * 0.64), c);
    let deck = top + 0.12;
    let (steps, wide) = (times(deck, 0.21), (inner * 0.42).clamp(0.6, 1.1));
    // So weit reicht die Treppe herum, dass über jeder Stufe zwei Meter frei bleiben
    let turn = (0.46 / inner).min(0.36);
    let start = 0.9;
    for i in 0..steps {
        let (a, y) = (start + i as f32 * turn, (i + 1) as f32 * deck / steps as f32);
        block(k, a, turn * 0.62, (inner - wide, inner + 0.08), (y - 0.20, y - 0.015));
    }
    // In der Plattform bleibt offen, was über den letzten Stufen liegt
    let end = start + steps as f32 * turn;
    let hole = |x: f32, z: f32| {
        let back = (end - x.atan2(z)).rem_euclid(TAU);
        x.hypot(z) > inner - wide - 0.05 && back < turn * 11.0
    };
    let (boards, wood) = (times(inner * 2.0, 0.26), k.wood());
    for x in row(boards, inner) {
        let half = (inner * inner - x * x).max(0.0).sqrt() + 0.12;
        for (a, b) in spans(half, |z| !hole(x, z)) {
            let turn = k.lean(0.3);
            let size = V(inner / boards as f32 - 0.003, 0.03, (b - a) * 0.5);
            k.tilt("timber", V(x, deck - 0.03, (a + b) * 0.5), size, turn, wood);
        }
    }
    for z in [-0.45, 0.45].map(|f| f * (inner - wide)) {
        let half = (inner * inner - z * z).sqrt() + 0.1;
        k.bar("timber", V(0.0, deck - 0.15, z), V(half, 0.09, 0.08), wood);
    }
    k.solid(Solid::Mesh);
}
/// Reste eines Hauses: drei Mauern, oben ausgebrochen, ein Fenster, Trümmer
pub fn ruin(k: &mut Kit) {
    let (h, half, seed) = (k.size * 0.5, 0.24, k.seed());
    let tall = k.size.y;
    // Zu den freien Enden hin bricht die Mauer ab
    let edge = move |x: f32, w: f32, keep: f32| {
        let n = fbm(x * 0.7 + w * 5.0, w * 3.0, 4, seed);
        tall * (keep + (1.0 - keep) * st(0.45, -0.25, n + 0.2 * (x * 2.0).sin()))
    };
    let (x, z) = (h.x - half, h.z - half);
    let sill = (tall * 0.32).min(1.2);
    let (wide, high) = (0.5, (tall * 0.34).min(1.2));
    k.moved(V(0.0, 0.0, z), |k| {
        courses(k, h.x, half, (0.0, tall), 0.26, |x, y| {
            let hole =
                x.abs() < wide && y > sill && y < sill + high || x.hypot(y - sill - high) < wide + 0.1 && y > sill;
            y < edge(x, 1.0, 0.72).max(if x.abs() < wide + 0.5 { sill + high + wide + 0.45 } else { 0.0 }) && !hole
        });
        super::masonry::ring(k, V(0.0, sill + high, 0.0), wide, 0.24, half + 0.02, 90.0);
        k.bar("stone", V(0.0, sill - 0.05, -0.03), V(wide + 0.12, 0.06, half + 0.05), k.stone());
    });
    for (s, keep) in [(-1.0, 0.45), (1.0, 0.18)] {
        k.moved(V(s * x, 0.0, -half), |k| {
            k.turned(90.0, |k| {
                // Entlang der Mauer zählt x nach vorne
                courses(k, z - half, half, (0.0, tall), 0.26, |x, y| {
                    let fall = 1.0 - 0.75 * st(-0.2, 1.0, x / z);
                    y < edge(x, 2.0 + s, keep) * fall
                });
            });
        });
    }
    let c = k.stone();
    for _ in 0..(k.size.x * k.size.z * 1.1) as usize {
        // Am meisten liegt vor den Mauern
        let (a, own) = (k.r() * TAU, 0.10 + 0.16 * k.r().powi(2));
        let far = 0.55 + 0.38 * k.r();
        let at = V(a.sin() * h.x * far, own * 0.45, a.cos() * h.z * far);
        let turn = Quat::from_rotation_y(k.r() * TAU) * Quat::from_rotation_x(k.s() * 0.5);
        k.tilt("stone", at, V(own * 1.3, own * 0.75, own), turn, c.round(own * 0.25).cell(0.06));
    }
    k.solid(Solid::Mesh);
}

use crate::{
    form::{arc, upright},
    kit::{Kit, Solid},
};
use glam::{Affine3A, Quat, Vec3};
use skald_asset::RawMesh;
use skald_start::models::mesh::{close, grid, vert};
use std::f32::consts::{PI, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

pub fn coin(k: &mut Kit) {
    let (r, t, flat) = (k.size.x * 0.5, k.size.z * 0.5, k.size.y / k.size.x);
    let c = k.iron().round(t * 0.3).cell(r * 0.08);
    let face = Affine3A::from_rotation_translation(upright(Vec3::Z), V(0.0, k.size.y * 0.5, 0.0));
    let line = [(0.0, -0.55), (0.80, -0.55), (0.84, -1.0), (0.96, -1.0), (1.0, -0.7)];
    let back = line.iter().rev().map(|(x, y)| (*x, -y));
    let line: Vec<_> = line.iter().copied().chain(back).map(|(x, y)| (x * r, y * t)).collect();
    k.inside(face, |k| {
        k.wheel("gold", &line, c, |a, _| 1.0 / (a.cos().powi(2) + (a.sin() / flat).powi(2)).sqrt());
    });
    let (long, wide, high) = (r * 0.30, r * 0.17, t * 0.85);
    for i in 0..5 {
        let turn = Quat::from_rotation_z(TAU * i as f32 / 5.0);
        let at = Affine3A::from_rotation_translation(turn, V(0.0, k.size.y * 0.5, 0.0));
        k.body("gold", V(wide, long, high), c, at, |p| {
            let up = p.y / long;
            let slim = if up < -0.4 { (up + 1.0) / 0.6 } else { (1.0 - up) / 1.4 };
            V(p.x * slim.max(0.04), p.y + long, p.z)
        });
    }
    k.key("parts.pickup = { score = \"coins\" }");
}
pub fn key(k: &mut Kit) {
    let (w, tall, t) = (k.size.x * 0.5, k.size.y, k.size.z * 0.5);
    let c = k.iron().cell(w * 0.12);
    let bow = V(0.0, tall - w, 0.0);
    k.rod("brass", &arc(bow, w - t, -90.0, 270.0, t, 40), c);
    k.pole("brass", V(0.0, 0.0, 0.0), V(0.0, tall - 2.0 * w + t, 0.0), t * 0.85, c);
    for y in [tall - 2.0 * w - t * 0.6, tall - 2.0 * w - t * 2.6] {
        k.moved(V(0.0, y, 0.0), |k| {
            let line = [(0.0, -0.6), (1.2, -0.6), (1.5, -0.2), (1.5, 0.2), (1.2, 0.6), (0.0, 0.6)];
            k.spin("brass", &line.map(|(r, y)| (r * t, y * t)), c);
        });
    }
    let high = tall * 0.055;
    for (y, long) in [(high * 1.3, 0.92), (high * 3.7, 0.66)] {
        k.bar("brass", V(w * long * 0.5, y, 0.0), V(w * long * 0.5, high, t * 0.55), c.round(t * 0.2));
    }
    k.key("parts.pickup = { item = \"key\" }");
}
pub fn heart(k: &mut Kit) {
    const LOW: f32 = -1.2;
    const HIGH: f32 = 1.56;
    let (h, plump, lean, tone) = (k.size * 0.5, k.vary(1.0, 0.04), k.s() * 0.03, k.r());
    let (to, mut m) = (k.at, RawMesh::default());
    grid(&mut m, "ruby", 64, 40, true, |u, v| {
        let ((s, c), (up, out)) = ((u * TAU).sin_cos(), ((v - 0.5) * PI).sin_cos());
        let (x, z) = (c * out, s * out);
        let side = (x * x + 0.0025).sqrt();
        let y = up * 1.2 + side * ((2.0 - side) / 1.5).sqrt();
        let full = 0.55 + 0.45 * ((y - LOW) / (HIGH - LOW)).clamp(0.0, 1.0);
        let high = (y - LOW) / (HIGH - LOW) * k.size.y;
        let p = V(x * h.x + high * lean, high, z * h.z * full * plump);
        vert(to.transform_point3(p), to.transform_vector3(V(x, up, z)), [1.0, 0.0, tone, 0.0])
    });
    close(&mut m, 0);
    k.add(m);
    k.key("parts.pickup = { heal = 25 }");
}
pub fn lever(k: &mut Kit) {
    const LEAN: f32 = 32.0;
    let (h, c, i) = (k.size * 0.5, k.stone(), k.iron());
    let foot = k.size.y * 0.24;
    for s in [-1.0, 1.0] {
        k.bar("stone", V(s * h.x * 0.6, foot * 0.5, 0.0), V(h.x * 0.4, foot * 0.5, h.z), c);
        k.bar("stone", V(0.0, foot * 0.5, s * h.z * 0.84), V(h.x * 0.24, foot * 0.49, h.z * 0.16), c);
        k.bar("iron", V(s * h.x * 0.27, foot + 0.004, 0.0), V(h.x * 0.06, 0.008, h.z * 0.74), i);
    }
    k.pole("iron", V(-h.x * 0.7, foot * 0.7, 0.0), V(h.x * 0.7, foot * 0.7, 0.0), h.x * 0.09, i);
    k.solid_box(V(0.0, foot * 0.5, 0.0), V(h.x, foot * 0.5, h.z));
    k.next_part("handle", V(0.0, foot * 0.7, 0.0));
    let long = (k.size.y - foot * 0.7) / LEAN.to_radians().cos() - h.x * 0.24;
    let way = Quat::from_rotation_x(LEAN.to_radians());
    let r = h.x * 0.11;
    k.inside(Affine3A::from_quat(way), |k| {
        k.rod("iron", &[(V(0.0, 0.0, 0.0), r * 1.3), (V(0.0, long * 0.7, 0.0), r)], i);
        let wood = k.wood().cell(0.02);
        k.rod("timber", &[(V(0.0, long * 0.62, 0.0), r * 1.5), (V(0.0, long, 0.0), r * 1.9)], wood);
        k.moved(V(0.0, long, 0.0), |k| {
            let line = [(0.0, -1.0), (0.7, -0.7), (1.0, 0.0), (0.7, 0.7), (0.0, 1.0)];
            k.spin("brass", &line.map(|(x, y)| (x * h.x * 0.24, y * h.x * 0.24)), i.cell(0.01));
        });
    });
    k.key(&format!("parts.switch = {{ text = \"Pull\", tilt = {} }}", -2.0 * LEAN));
}
pub fn plate(k: &mut Kit) {
    let (h, c) = (k.size * 0.5, k.stone().round(k.size.y * 0.12).cell(0.05));
    let rim = h.x.min(h.z) * 0.16;
    for s in [-1.0, 1.0] {
        k.bar("stone", V(s * (h.x - rim * 0.5), h.y * 0.8, 0.0), V(rim * 0.5, h.y * 0.8, h.z), c);
        k.bar("stone", V(0.0, h.y * 0.8, s * (h.z - rim * 0.5)), V(h.x - rim, h.y * 0.79, rim * 0.5), c);
    }
    k.solid(Solid::Box(V(0.0, h.y * 0.7, 0.0), V(h.x, h.y * 0.7, h.z), 0.0));
    k.next_part("pad", Vec3::ZERO);
    let (x, z, i) = (h.x - rim * 1.1, h.z - rim * 1.1, k.iron());
    k.bar("stone", V(0.0, h.y, 0.0), V(x, h.y, z), c);
    let edge = [(V(0.0, 0.0, z * 0.7), x * 0.7, 0.0), (V(x * 0.7, 0.0, 0.0), z * 0.7, 90.0)];
    for (at, half, turn) in edge.into_iter().flat_map(|(at, half, turn)| [(at, half, turn), (-at, half, turn)]) {
        let to = Affine3A::from_rotation_translation(Quat::from_rotation_y(f32::to_radians(turn)), at);
        k.inside(to, |k| k.bar("brass", V(0.0, k.size.y, 0.0), V(half, k.size.y * 0.05, rim * 0.18), i));
    }
    let (reach, deep) = (h.x.min(h.z), -k.size.y * 0.3);
    k.key(&format!("parts.switch = {{ by = \"weight\", reach = {reach:.2}, press = [0, {deep:.3}, 0] }}"));
}

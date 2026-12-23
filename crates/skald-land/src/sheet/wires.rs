//! Leitungen, die von Mast zu Mast durchhängen.
use super::{
    Sheet,
    sweep::{Cut, cut, sweep},
};
use crate::{land::Land, line::Line};
use glam::{Mat3, Vec2, Vec3};

/// So viele Seiten hat ein Draht. Er ist nie dicker als ein paar Bildpunkte
const SIDES: usize = 5;

pub fn wires(land: &Land, l: &Line, out: &mut Vec<Sheet>) {
    for (nr, d) in l.desc.place.iter().enumerate() {
        let Some(w) = d.wires.as_ref().filter(|w| !w.at.is_empty()) else { continue };
        let mut poles = land.along(l, d);
        if l.way.closed() {
            poles.extend(poles.first().copied());
        }
        // Wo der Draht an einem Mast hängt
        let hook = |k: usize, at: [f32; 3]| {
            let (yaw, pitch) = (poles[k].yaw.to_radians(), poles[k].pitch.to_radians());
            poles[k].pos + Mat3::from_rotation_y(yaw) * Mat3::from_rotation_x(pitch) * (Vec3::from(at) * poles[k].scale)
        };
        for k in 1..poles.len() {
            let mut o =
                Sheet { name: format!("{}_wire_{nr}_{k}", l.name), material: w.material.clone(), ..Default::default() };
            for at in &w.at {
                hang(&mut o, hook(k - 1, *at), hook(k, *at), w.sag, w.width * 0.5);
            }
            out.push(o);
        }
    }
}
fn hang(out: &mut Sheet, a: Vec3, b: Vec3, sag: f32, r: f32) {
    let long = a.distance(b);
    if long < 0.1 {
        return;
    }
    let side = Vec3::new(a.z - b.z, 0.0, b.x - a.x).normalize_or(Vec3::X);
    let ring: Vec<Cut> = (0..=SIDES)
        .map(|k| (k, Vec2::from_angle(-std::f32::consts::TAU * k as f32 / SIDES as f32) * r))
        .map(|(k, p)| cut(p.x, p.y, k as f32 / SIDES as f32 * 0.1))
        .collect();
    let place = |s: f32, c: Cut| {
        let t = s / long;
        a.lerp(b, t) + side * c.x + Vec3::Y * (c.y - sag * 4.0 * t * (1.0 - t))
    };
    sweep(out, [0.0, long], 1.0, |_| vec![ring.clone()], place);
}

//! Mögliche Plätze: Raster auf einer Fläche, Kreise um ein Ding, Stellen an einer Wand.
use super::{Facing, On, Side, Spot, Wish};
use crate::see::around::yaw_of;
use glam::{Quat, Vec3};

pub fn all(q: &Wish) -> Vec<Spot> {
    let flat: Vec<(Vec3, Option<Vec3>)> = match (q.against, q.beside) {
        (Some(id), _) => wall(q, id),
        (None, Some((id, side))) => ring(q, id, side),
        _ => grid(q),
    };
    flat.into_iter().filter_map(|(p, away)| stand(q, p, away)).flat_map(|s| turned(q, s)).collect()
}
/// Raster über das Ding, auf dem es stehen soll, sonst um `near`
fn grid(q: &Wish) -> Vec<(Vec3, Option<Vec3>)> {
    const N: i32 = 20;
    let body = if let On::Thing(id) = q.on { q.space.body(id).map(|i| &q.space.bodies[i]) } else { None };
    let (lo, hi) = body.map_or((q.near - Vec3::splat(q.far), q.near + Vec3::splat(q.far)), |b| (b.lo, b.hi));
    let at = |k: i32, a: f32, b: f32| a + (b - a) * (k as f32 + 0.5) / N as f32;
    (0..N * N).map(|k| (Vec3::new(at(k % N, lo.x, hi.x), hi.y.max(q.near.y), at(k / N, lo.z, hi.z)), None)).collect()
}
/// Rundherum in verschiedenen Abständen
fn ring(q: &Wish, id: u32, side: Side) -> Vec<(Vec3, Option<Vec3>)> {
    let Some((mid, half, yaw)) = extent(q, id) else { return vec![] };
    let own = half_size(q).with_y(0.0).max_element();
    let mut out = vec![];
    for k in 0..48 {
        // 0 = vor dem Ding, dann nach links, gesehen von ihm aus
        let a = k as f32 * 7.5;
        let near = |to: f32| (a - to + 180.0).rem_euclid(360.0) - 180.0;
        let fits = match side {
            Side::Any => true,
            Side::Front => near(0.0).abs() <= 30.0,
            Side::Left => near(90.0).abs() <= 30.0,
            Side::Back => near(180.0).abs() <= 30.0,
            Side::Right => near(270.0).abs() <= 30.0,
        };
        if !fits {
            continue;
        }
        let d = Quat::from_rotation_y(yaw + a.to_radians()) * Vec3::NEG_Z;
        // Rand des Dings in dieser Richtung: sein Quader
        let edge = (half.x / d.x.abs().max(1e-3)).min(half.z / d.z.abs().max(1e-3));
        for more in [0.0, 0.25, 0.6] {
            out.push((mid + d * (edge + own + q.gap + more), None));
        }
    }
    out
}
/// Stellen, an denen die Rückseite eine senkrechte Fläche berührt
fn wall(q: &Wish, id: u32) -> Vec<(Vec3, Option<Vec3>)> {
    let Some(b) = q.space.body(id).map(|i| &q.space.bodies[i]) else { return vec![] };
    let half = half_size(q);
    let floor = |p: Vec3| q.w.below(p.x, p.z, p.y).y;
    let far = b.size().with_y(0.0).length() + 2.0;
    let mid = b.lo.midpoint(b.hi);
    let mut out = vec![];
    for k in 0..64 {
        let d = Quat::from_rotation_y(k as f32 / 32.0 * std::f32::consts::PI) * Vec3::NEG_Z;
        let across = Vec3::Y.cross(d);
        for j in -6..=6 {
            let from = mid + d * far + across * (far * 0.5 * j as f32 / 6.0);
            // In halber Höhe des Dings nach der Wand tasten
            let from = from.with_y(floor(from.with_y(b.hi.y + 1.0)).max(b.lo.y) + half.y.min(b.size().y * 0.5));
            let Some((t, tri)) = b.ray(from, -d, far * 2.0) else { continue };
            let [p, r, s] = b.tri(tri);
            let n = (r - p).cross(s - p).normalize_or(Vec3::Y);
            let n = if n.dot(d) < 0.0 { -n } else { n };
            if n.y.abs() < 0.35 && n.dot(d) > 0.5 {
                let away = n.with_y(0.0).normalize();
                out.push((from - d * t + away * (half.z + 0.02 + q.gap.min(0.0)), Some(away)));
            }
        }
    }
    out
}
/// Mitte, halbe Kanten und Drehung eines Dings oder einer Figur
fn extent(q: &Wish, id: u32) -> Option<(Vec3, Vec3, f32)> {
    let e = q.w.get(id)?;
    let yaw = e.char.as_ref().map_or_else(|| e.rot.to_euler(glam::EulerRot::YXZ).0, |c| c.yaw.to_radians());
    Some(match (q.space.body(id), &e.char) {
        (Some(i), _) => {
            let b = &q.space.bodies[i];
            (b.lo.midpoint(b.hi).with_y(e.pos.y), b.size() * 0.5, yaw)
        }
        (_, Some(c)) => (e.pos, Vec3::splat(c.desc.radius * e.scale.x), yaw),
        _ => (e.pos, Vec3::ZERO, yaw),
    })
}
fn half_size(q: &Wish) -> Vec3 {
    (q.shape.max - q.shape.min) * q.scale * 0.5
}
/// Auf die Fläche darunter stellen
fn stand(q: &Wish, p: Vec3, away: Option<Vec3>) -> Option<(Vec3, u32, Option<Vec3>)> {
    let skip = |b: &crate::see::space::Body| b.id == q.own || b.soft || matches!(q.on, On::Thing(t) if t != b.id);
    // Von oben auf ein Ding, am Boden nur aus Kniehöhe: sonst steht es auf Dächern
    let from = if let On::Thing(_) = q.on { p.y + 1.0 } else { q.w.below(p.x, p.z, p.y + 0.8).y.max(p.y - 40.0) + 0.6 };
    let from = p.with_y(from);
    let hit = q.space.ray(from, Vec3::NEG_Y, 60.0, skip);
    let soil = q.space.soil(p).unwrap_or(0.0);
    let top = hit.as_ref().map(|h| (from.y - h.dist, h.body.map_or(0, |b| q.space.bodies[b].id)));
    let (y, on) = match (q.on, top) {
        (On::Thing(_), t) => t?,
        (On::Ground, Some(t)) if t.0 > soil => t,
        _ => (soil, 0),
    };
    // Der Nullpunkt vieler Modelle liegt nicht auf ihrer Unterseite
    Some((p.with_y(y - q.shape.min.y * q.scale.y), on, away))
}
/// Blickrichtung nach Wunsch. Ohne Wunsch mehrere, damit auch enge Stellen passen
fn turned(q: &Wish, (pos, on, away): (Vec3, u32, Option<Vec3>)) -> Vec<Spot> {
    let to = |p: Vec3| yaw_of(p - pos).to_degrees();
    let yaws = match (q.facing, away) {
        (Facing::Yaw(y), _) => vec![y],
        (Facing::Point(p), _) => vec![to(p)],
        (Facing::Camera, _) => vec![to(q.cam.pos)],
        (Facing::Free, Some(n)) => vec![yaw_of(n).to_degrees()],
        (Facing::Free, None) => vec![to(q.cam.pos), to(q.cam.pos) + 90.0],
    };
    yaws.into_iter().map(|y| Spot { pos, yaw: y.rem_euclid(360.0), on, score: 0.0, why: vec![] }).collect()
}

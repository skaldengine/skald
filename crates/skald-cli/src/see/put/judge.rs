//! Taugt ein Platz? Harte Gründe dagegen und Punkte dafür.
use super::{On, Spot, Wish};
use crate::see::{name::label, space::Body};
use glam::Vec3;

/// So viel darf eine Ecke über oder im Boden stehen, in Metern
const UNEVEN: f32 = 0.12;

pub fn judge(q: &Wish, mut s: Spot) -> Result<Spot, String> {
    let b = Body::new(q.own, q.shape.clone(), s.xform(q.scale));
    if q.against.is_none() && q.beside.is_none() && q.on == On::Ground && s.pos.distance(q.near) > q.far {
        return Err("it was too far away".into());
    }
    s.score = 1.0;
    s.pos.y += even(q, &b, &mut s)?;
    let b = Body::new(q.own, q.shape.clone(), s.xform(q.scale));
    free(q, &b, &mut s)?;
    if let Some(w) = &q.walk {
        let near = b.size().with_y(0.0).length() * 0.5 + 0.7;
        if w.reaches(s.pos, near) != Some(true) {
            return Err("nobody can walk there".into());
        }
        s.why.push("reachable".into());
    }
    s.score += seen(q, &b, &mut s);
    // Näher am gewünschten Ort ist besser
    s.score -= s.pos.distance(q.near) / q.far.max(1.0) * 0.5;
    Ok(s)
}
/// Trägt der Boden an allen Ecken? Rückgabe: So weit muss es herunter, damit keine schwebt
fn even(q: &Wish, b: &Body, s: &mut Spot) -> Result<f32, String> {
    let (lo, hi) = (q.shape.min, q.shape.max);
    let inset = |a: f32, z: f32, k: f32| a + (z - a) * k;
    let (mut least, mut most) = (f32::MAX, f32::MIN);
    for (u, v) in [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9), (0.5, 0.5)] {
        let p = b.m.transform_point3(Vec3::new(inset(lo.x, hi.x, u), lo.y, inset(lo.z, hi.z, v)));
        let skip = |o: &Body| o.id == q.own || o.soft || matches!(q.on, On::Thing(t) if t != o.id);
        let up = 0.5;
        let soil = q.space.soil(p).unwrap_or(0.0);
        let solid = q.space.ray(p + Vec3::Y * up, Vec3::NEG_Y, 3.0, skip).map(|h| p.y + up - h.dist);
        let y = match (q.on, solid) {
            (On::Thing(_), None) => return Err("an edge stuck out over the surface".into()),
            (On::Thing(_), Some(y)) => y,
            (_, y) => y.map_or(soil, |y| y.max(soil)),
        };
        (least, most) = (least.min(y - p.y), most.max(y - p.y));
    }
    // Große Dinge vertragen mehr Unebenheit
    let limit = UNEVEN + b.size().with_y(0.0).length() * 0.06;
    if most - least > limit {
        return Err("the ground was too uneven".into());
    }
    s.score += 0.6 * (1.0 - (most - least) / limit);
    s.why.push(format!("ground even to {:.0} cm", (most - least) * 100.0));
    // Lieber etwas im Boden als eine Ecke in der Luft
    Ok(least)
}
/// Steckt es in etwas, und wie viel Platz bleibt?
fn free(q: &Wish, b: &Body, s: &mut Spot) -> Result<(), String> {
    const ROOM: f32 = 0.6;
    let grow = Vec3::splat(ROOM);
    let points = b.samples(60);
    let mut room = ROOM;
    let way = |o: &Body| format!("{} was in the way", q.w.get(o.id).map_or("something".into(), |e| label(q.w, e)));
    for o in q.space.near(b.lo - grow, b.hi + grow).into_iter().map(|i| &q.space.bodies[i]) {
        if o.id == q.own || o.soft || o.land() {
            continue;
        }
        let bears = o.id == s.on || Some(o.id) == q.against;
        for (p, _) in &points {
            // Auf der Unterlage steht es, an der Wand lehnt es: Dort zählt nur, was tief darin steckt
            if bears && (p.y < b.lo.y + b.size().y * 0.15 || Some(o.id) == q.against) {
                continue;
            }
            if o.holds(*p) {
                return Err(way(o));
            }
            if !bears && let Some(d) = o.distance(*p, room) {
                room = d;
            }
        }
        // Dünnes und Großes fällt zwischen die Punkte: umgekehrt noch einmal
        // Was nur unten hineinreicht, ist Boden
        let low = b.lo.y + b.size().y * 0.15;
        if !bears && o.samples(60).iter().any(|(p, _)| p.y > low && b.holds(*p)) {
            return Err(way(o));
        }
    }
    let blocks = |e: &&skald_core::world::Entity| e.char.is_some() && e.id != q.own && e.visible;
    for e in q.w.entities.iter().filter(blocks) {
        let r = e.char.as_ref().map_or(0.3, |c| c.desc.radius) * e.scale.x;
        let near = e.pos.clamp(b.lo, b.hi).with_y(0.0).distance(e.pos.with_y(0.0));
        if near < r && e.pos.y < b.hi.y && e.pos.y + 1.8 > b.lo.y {
            return Err("a character stood there".into());
        }
    }
    if q.against.is_none() && room < 0.03 {
        return Err("it would touch something".into());
    }
    s.score += room / ROOM * 0.4;
    s.why.push(if room >= ROOM { "free all around".into() } else { format!("{room:.2} m to the next thing") });
    Ok(())
}
/// Sieht die Kamera es?
fn seen(q: &Wish, b: &Body, s: &mut Spot) -> f32 {
    let mid = b.lo.midpoint(b.hi);
    let (way, ahead) = (mid - q.cam.pos, (q.cam.target - q.cam.pos).normalize_or(Vec3::NEG_Z));
    let d = way.length().max(0.1);
    // Halber Bildwinkel, das Bild ist breiter als hoch
    let side = way / d;
    let inside = side.dot(ahead) > (q.cam.fov.to_radians() * 0.5 * 1.4).cos();
    let clear = q.space.ray(q.cam.pos, side, d - b.size().length() * 0.5, |o| o.id == q.own || o.soft).is_none();
    s.why.push(match (inside, clear) {
        (true, true) => "in view".into(),
        (true, false) => "hidden from the camera".into(),
        _ => "outside the picture".into(),
    });
    if inside && clear { 0.6 } else { 0.0 }
}

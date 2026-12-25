//! Fehler in 2D: Körper in Wänden, Schwebendes, Spalten im Boden, Bilder neben dem Punktraster, was niemand sieht.
use super::{above, middle};
use crate::see::{
    find::Finding,
    name::{label, named},
};
use glam::Vec2;
use skald_core::scene::flat2d::{BodyKind, Style};
use skald_core::world::{Entity, World};

pub fn faults(w: &World, still: impl Fn(u32) -> bool) -> Vec<Finding> {
    let Some(p) = &w.flat else { return vec![] };
    let mut out = vec![];
    for e in w.entities.iter().filter(|e| e.visible) {
        out.extend(stuck(w, e));
        if p.desc.canvas.gravity > 0.0 && still(e.id) {
            out.extend(floats(w, e));
        }
        out.extend(grid(w, e));
        out.extend(outside(w, e));
    }
    out.extend(twice(w));
    out
}
fn kind(e: &Entity) -> Option<BodyKind> {
    e.body2.as_ref().filter(|b| b.on).map(|b| b.desc.kind)
}
/// Ein Läufer oder loser Körper steckt in etwas Festem
fn stuck(w: &World, e: &Entity) -> Option<Finding> {
    const DEEP: f32 = 0.05;
    if !matches!(kind(e)?, BodyKind::Mover | BodyKind::Loose) {
        return None;
    }
    let (mid, half) = middle(e)?;
    let half = half - DEEP;
    let hit = w.flat.as_ref()?.stage.solids.hit(mid - half, mid + half, e.id).filter(|s| !s.one_way)?;
    let by = w.get(hit.owner).map_or("the map".to_string(), |e| label(w, e));
    let deep = (hit.max - mid + half).min(mid + half - hit.min).min_element() + DEEP;
    let text = format!("its body is {deep:.2} m inside {by}");
    let up = hit.max.y - (mid.y - half.y - DEEP);
    let fix = format!("move it, for example up by {up:.2} m, or make body.size smaller");
    Some(Finding::new("stuck", e, deep, DEEP, text).fix(fix))
}
/// Festes mit Bild und Stehendes, das nichts berührt. Was ein Skript bewegt, darf schweben
fn floats(w: &World, e: &Entity) -> Option<Finding> {
    const AIR: f32 = 0.08;
    // Nur wer von selbst nirgends hinfällt: Bilder am Boden ohne Körper kennt niemand als solche
    if e.sprite.is_none() || !matches!(kind(e)?, BodyKind::Solid) || e.body2.as_ref()?.desc.one_way {
        return None;
    }
    let (mid, half) = middle(e)?;
    let touch = Vec2::splat(AIR);
    if w.flat.as_ref()?.stage.solids.hit(mid - half - touch, mid + half + touch, e.id).is_some() {
        return None;
    }
    let up = above(w, e, 3.0)?;
    let text = format!("hangs {up:.2} m above the ground and touches nothing");
    Some(
        Finding::new("floats", e, up, AIR, text).fix(format!("lower pos by {up:.2}, or one_way = true for a platform")),
    )
}
/// Im Pixelstil: Bilder in krummer Größe haben Punkte, die nicht auf das Raster passen
fn grid(w: &World, e: &Entity) -> Option<Finding> {
    let c = &w.flat.as_ref()?.desc.canvas;
    let s = e.sprite.as_ref()?;
    if c.style != Style::Pixel || s.squash != [1.0; 2] {
        return None;
    }
    let texels = s.drawn.sheet.texels.unwrap_or(c.texels);
    let k = e.scale.x.abs() * c.texels / texels;
    if s.desc.size.is_some() || (k - k.round()).abs() < 1e-3 && k > 0.5 {
        return None;
    }
    let text = format!("its points are {k:.2} times as large as those of the rest of the picture");
    let fix = "use a whole number as scale, or draw the picture in the right size".to_string();
    Some(Finding::new("off_grid", e, (k - k.round()).abs().max(0.01), 0.001, text).fix(fix))
}
/// Außerhalb dessen, was die Kamera je zeigt
fn outside(w: &World, e: &Entity) -> Option<Finding> {
    let c = &w.flat.as_ref()?.desc.canvas;
    let [l, b, r, t] = c.bounds?;
    let s = e.sprite.as_ref()?;
    if w.flat.as_ref()?.desc.layers[s.layer].parallax.both() != [1.0; 2] || !(named(e) || e.body2.is_some()) {
        return None;
    }
    const EDGE: f32 = 3.0;
    let p = e.pos.truncate();
    let off = (Vec2::new(l, b) - p).max(p - Vec2::new(r, t)).max_element();
    let text = format!("lies {off:.1} m outside [canvas] bounds, nobody ever sees it");
    (off > EDGE).then(|| Finding::new("outside", e, off, EDGE, text).fix("move it inside or enlarge bounds".into()))
}
/// Dasselbe Bild zweimal an derselben Stelle
fn twice(w: &World) -> Vec<Finding> {
    let mut seen = std::collections::HashMap::new();
    let mut out = vec![];
    for e in w.entities.iter().filter(|e| e.visible) {
        let Some(s) = &e.sprite else { continue };
        let at = [e.pos.x, e.pos.y].map(|v| (v * 50.0).round() as i32);
        if let Some(o) = seen.insert((s.desc.image.clone(), s.layer, at), e) {
            let text = format!("the same picture as {} in the same place", label(w, o));
            out.push(Finding::new("doubled", e, 1.0, 0.0, text).fix("delete one of them".into()));
        }
    }
    out
}

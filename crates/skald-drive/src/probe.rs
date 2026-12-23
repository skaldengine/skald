//! Wo ein Rad den Boden berührt. Auf glatter Straße genügt eine Probe. An Kanten und Kerbs tasten fünf den Umriss des
//! Reifens ab: So steigt er schon an der Kante hoch, statt hineinzufallen.
use crate::surface::{Ground, Spot, Surfaces, bumps};
use glam::Vec3;

/// Ein Rad im Raum
#[derive(Clone, Copy, Debug)]
pub struct Rim {
    pub hub: Vec3,
    /// Nach oben entlang der Feder, nach vorn und entlang der Achse nach rechts
    pub up: Vec3,
    pub fwd: Vec3,
    pub axis: Vec3,
    pub radius: f32,
    pub width: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    /// So weit ist der Reifen eingedrückt, Meter
    pub depth: f32,
    pub at: Vec3,
    pub normal: Vec3,
    pub spot: Spot,
}

pub fn contact(g: &dyn Ground, all: &Surfaces, r: &Rim) -> Option<Contact> {
    // Von der Nabe aus: ein Auto, das unter einer Brücke steht, soll nicht darauf stehen
    let lift = r.radius * 0.35;
    let reach = lift + r.radius * 1.4;
    let cast = |off: Vec3| g.cast(r.hub + off + r.up * lift, -r.up, reach);
    let plane = |s: Spot, off: Vec3| {
        let at = r.hub + off + r.up * (lift - s.dist);
        // Tiefster Punkt der Lauffläche über dieser Ebene
        let tilt = (s.normal - r.axis * s.normal.dot(r.axis)).length().max(0.2);
        Contact { depth: r.radius - (r.hub + off - at).dot(s.normal) / tilt, at, normal: s.normal, spot: s }
    };
    let mid = cast(Vec3::ZERO).map(|s| plane(s, Vec3::ZERO));
    let mut best = mid;
    if mid.is_none_or(|c| !c.spot.even) {
        let mut offer = |c: Contact, more: f32| {
            if best.is_none_or(|b| c.depth > b.depth + more) {
                best = Some(c);
            }
        };
        for side in [-0.36, 0.36] {
            let off = r.axis * (side * r.width);
            cast(off).into_iter().for_each(|s| offer(plane(s, off), 0.0005));
        }
        for x in [-0.6, 0.6] {
            let off = r.fwd * (x * r.radius);
            let Some(s) = cast(off) else { continue };
            // Der Kreis des Reifens über dieser Stelle
            let low = r.radius * (1.0 - x * x as f32).sqrt();
            let at = r.hub + off + r.up * (lift - s.dist);
            let depth = low - (s.dist - lift);
            if depth > 0.0 {
                offer(Contact { depth, at, normal: (r.hub - at).normalize_or(r.up), spot: s }, 0.002);
            }
        }
    }
    let mut c = best?;
    let s = all.get(c.spot.surface);
    if s.rough > 0.0 {
        c.depth += bumps(c.at.x / s.wave, c.at.z / s.wave) * s.rough;
    }
    (c.depth > 0.0).then_some(c)
}

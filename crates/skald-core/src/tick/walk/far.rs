//! Wie genau eine Figur gerechnet wird: nah an der Kamera alles, weiter weg seltener und gröber.
use crate::world::{Entity, World};
use glam::Vec3;
use skald_render::Camera;

/// Entfernungen für eine Figur von 1,80 m bei 50° Blickwinkel: bis hierher in jedem, in jedem zweiten Bild
const EVERY: f32 = 20.0;
const SECOND: f32 = 38.0;
/// Außerhalb des Bildes zählt nur noch der Schatten
const HIDDEN: f32 = 8.0;

/// Woher geschaut wird
pub(super) struct Sight {
    eye: Vec3,
    dir: Vec3,
    /// Sinus und Kosinus vom halben Öffnungswinkel bis in die Ecke des Bildes
    edge: (f32, f32),
    zoom: f32,
    /// Diese Entfernung gilt für alle, statt zu messen
    same: Option<f32>,
}
pub(super) struct Far {
    /// Neue Haltung in jedem wievielten Bild
    pub every: u32,
    /// 0 = genau, 1 = so grob es geht
    pub coarse: f32,
    /// Scheinbare Entfernung in Metern
    pub away: f32,
}
impl Sight {
    /// In einer Runde, die zurückspulen kann, ist nichts fern, und wo niemand zusieht, alles
    pub fn of_world(w: &World) -> Self {
        let same = if w.base.is_some() { Some(0.0) } else { (w.blind && !w.seen).then_some(f32::MAX) };
        Self { same, ..Self::new(&w.cam) }
    }
    fn new(c: &Camera) -> Self {
        let half = (c.fov * 0.5).to_radians().tan();
        // Breitbild 21:9 und die Ecke dazu
        let edge = (half * 2.6).atan();
        let zoom = half / 25f32.to_radians().tan();
        Self { eye: c.pos, dir: (c.target - c.pos).normalize_or(Vec3::NEG_Z), edge: edge.sin_cos(), zoom, same: None }
    }
    pub fn of(&self, e: &Entity) -> Far {
        let Some(c) = &e.char else { return Far { every: 1, coarse: 0.0, away: 0.0 } };
        let size = e.scale.x * c.anim.rig.unit().max(0.2) * c.desc.detail;
        let mid = e.pos + Vec3::Y * 0.5 * c.desc.height * e.scale.y - self.eye;
        let away = self.same.unwrap_or(mid.length() * self.zoom / size.max(1e-3));
        // Kugel um die Figur gegen den Kegel des Blicks
        let (along, r) = (mid.dot(self.dir), c.desc.height * e.scale.y);
        let across = (mid.length_squared() - along * along).max(0.0).sqrt();
        let seen = self.same.is_some() || e.visible && across * self.edge.1 - along * self.edge.0 < r;
        // Was eine Klinge trifft, darf nicht von der Kamera abhängen
        let busy = c.attack.is_some()
            || c.marks.hands.is_some()
            || c.marks.lean.is_some()
            || c.frozen
            || c.travel.is_some()
            || c.pair != 0
            || c.doll.is_some()
            || c.anim.bound();
        let every = match away {
            _ if busy => 1,
            a if !seen && a > HIDDEN => 4,
            a if a < EVERY => 1,
            a if a < SECOND => 2,
            _ => 4,
        };
        let coarse = if busy { 0.0 } else { ((away - 12.0) / 28.0).clamp(0.0, 1.0) };
        Far { every, coarse, away }
    }
}

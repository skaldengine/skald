//! Dinge, die zum Auge gehören: Waffe und Arme in der Ich-Ansicht, eine Laterne, eine Karte. Sie haben einen eigenen
//! Blickwinkel und ragen nicht in Wände: Zum Auge hin verkleinert sehen sie genauso aus, stehen aber davor.
use super::{Entity, HELD, World};
use glam::{Mat4, Quat, Vec3};
use skald_render::Camera;

#[derive(Clone, Copy, Debug)]
pub struct Held {
    /// Lage vor dem Auge oder auf `on`, −z ist vorn
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    /// Eigener Blickwinkel, senkrecht in Grad
    pub fov: f32,
    /// Liegt auf einem anderen Ding vor dem Auge
    pub on: Option<u32>,
    /// Vor dem Auge welches Bildes, ab 0. Die anderen zeigen es nicht
    pub pane: usize,
}
/// So klein steht es in der Welt. Näher als 12 cm schneidet das Bild damit nichts ab, und 80 cm lange Waffen
/// bleiben im Körper der Figur
const SHRINK: f32 = 0.42;

/// Blick des Auges in der Welt
#[derive(Clone, Copy)]
pub(crate) struct Gaze {
    world: Mat4,
    /// tan des halben Blickwinkels
    half: f32,
}
impl Gaze {
    fn new(c: &Camera) -> Self {
        Self { world: c.view().inverse(), half: (c.fov.to_radians() * 0.5).tan() }
    }
    /// `small`: verkleinert, wie es gezeichnet wird
    fn space(&self, fov: f32, small: bool) -> Mat4 {
        let k = self.half / (fov.clamp(10.0, 120.0).to_radians() * 0.5).tan();
        let s = if small { SHRINK } else { 1.0 };
        self.world * Mat4::from_scale(Vec3::new(k, k, 1.0) * s)
    }
}
impl Held {
    fn local(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rot, self.pos)
    }
}

impl World {
    /// Blick durch das Bild, das gerade gezeichnet wird
    pub(crate) fn gaze(&self) -> Gaze {
        self.gaze_in(self.panes.now)
    }
    fn gaze_in(&self, pane: usize) -> Gaze {
        Gaze::new(&self.shaken(pane))
    }
    /// Der Blick jedes Bildes
    fn gazes(&self) -> Vec<Gaze> {
        (0..self.panes.count()).map(|k| self.gaze_in(k)).collect()
    }
    pub(crate) fn any_held(&self) -> bool {
        self.entities.next(0, HELD).is_some()
    }
    /// Lage vor dem Auge: Blickwinkel des untersten Dings und alles darauf
    fn stack(&self, h: &Held) -> (f32, Mat4) {
        let (mut m, mut fov, mut on) = (h.local(), h.fov, h.on);
        // Mehr Stufen braucht keine Waffe, und ein Kreis hält nichts auf
        for _ in 0..6 {
            let Some(p) = on.and_then(|i| self.get(i)).and_then(|e| e.held.as_ref()) else { break };
            (m, fov, on) = (p.local() * m, p.fov, p.on);
        }
        (fov, m)
    }
    /// Wie ein Ding vor dem Auge gezeichnet wird
    pub(super) fn drawn(&self, h: &Held, g: &Gaze) -> Mat4 {
        let (fov, m) = self.stack(h);
        g.space(fov, true) * m
    }
    /// Ist etwas davon verborgen, worauf es liegt?
    pub(super) fn veiled(&self, h: &Held) -> bool {
        h.on.is_some_and(|i| self.get(i).is_none_or(|p| !p.visible || p.held.as_ref().is_some_and(|h| self.veiled(h))))
    }
    /// Alle Lagen merken: Wo war es im letzten Bild?
    pub fn remember(&mut self) {
        self.entities.rest();
        self.remember_held();
    }
    pub(crate) fn remember_held(&mut self) {
        let mut held = self.held().peekable();
        if held.peek().is_none() {
            return;
        }
        let all = self.gazes();
        for (i, h) in held {
            self.entities[i].prev = self.drawn(&h, all.get(h.pane).unwrap_or(&all[0]));
        }
    }
    /// Was vor dem Auge ist, mit seinem Platz in der Liste
    fn held(&self) -> impl Iterator<Item = (usize, Held)> + use<> {
        let all: Vec<_> = self.entities.places(HELD).filter_map(|i| Some((i, self.entities[i].held?))).collect();
        all.into_iter()
    }
    /// Gerade erst vor das Auge genommen: Es kommt von nirgendwo her
    pub(crate) fn fresh_held(&mut self, id: u32) {
        if let Some((i, h)) = self.index(id).and_then(|i| Some((i, self.entities[i].held?))) {
            self.entities[i].prev = self.drawn(&h, &self.gaze_in(h.pane));
        }
    }
    /// Ort und Drehung in der Welt nachführen, für Lichter, Teilchen und Angehängtes
    pub(crate) fn hold_up(&mut self) {
        if !self.any_held() {
            return;
        }
        let all = self.gazes();
        for (i, h) in self.held() {
            let ((fov, m), g) = (self.stack(&h), all.get(h.pane).unwrap_or(&all[0]));
            let e = &mut self.entities[i];
            e.pos = g.space(fov, false).transform_point3(m.w_axis.truncate());
            e.rot = (Quat::from_mat4(&g.world) * Quat::from_mat4(&m)).normalize();
        }
    }
    /// Stelle eines Dings in der Welt, `p` in seinen Achsen. Vor dem Auge dort, wo man sie sieht
    pub fn spot(&self, e: &Entity, p: Vec3) -> Vec3 {
        match &e.held {
            Some(h) => {
                let (fov, m) = self.stack(h);
                self.gaze_in(h.pane).space(fov, false).transform_point3(m.transform_point3(p))
            }
            None => e.xform().transform_point3(p),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Bildpunkt einer Kamera, −1 bis 1 in der Höhe
    fn screen(c: &Camera, p: Vec3) -> (f32, f32) {
        let (q, t) = (c.view().transform_point3(p), (c.fov.to_radians() * 0.5).tan());
        (q.x / (-q.z * t), q.y / (-q.z * t))
    }
    #[test]
    fn looks_as_if_seen_with_its_own_field_of_view() {
        let c = Camera {
            pos: Vec3::new(3.0, 1.7, -2.0),
            target: Vec3::new(5.0, 1.2, 4.0),
            fov: 70.0,
            ..Default::default()
        };
        let own = Camera { fov: 50.0, ..c };
        let p = Vec3::new(0.1, -0.12, -0.4);
        let g = Gaze::new(&c);
        let want = screen(&own, own.view().inverse().transform_point3(p));
        for small in [true, false] {
            let at = g.space(50.0, small).transform_point3(p);
            let (x, y) = screen(&c, at);
            assert!((x - want.0).abs() < 1e-3 && (y - want.1).abs() < 1e-3, "{x} {y} {want:?}");
            assert!((at.distance(c.pos) < 0.3) == small);
        }
    }
}

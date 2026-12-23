//! Zwischen Welt und Bildschirm umrechnen, mit derselben Kamera wie der Renderer.
use super::Cam;
use crate::inside::Frame;
use egui::{Pos2, Rect, pos2};
use glam::{Mat4, Vec3};
use skald_render::Camera;

#[derive(Clone, Copy, Debug)]
pub struct Proj {
    vp: Mat4,
    inv: Mat4,
    pub cam: Cam,
    pub rect: Rect,
    /// Meter der Welt je Einheit
    pub unit: f32,
}
impl Proj {
    pub fn new(cam: &Cam, rect: Rect) -> Self {
        let view = Camera { pos: cam.pos, target: cam.pos + cam.forward(), ..Default::default() }.view();
        let sides = (rect.width() / rect.height().max(1.0)).max(0.01);
        let vp = Mat4::perspective_infinite_reverse_rh(cam.fov.to_radians(), sides, 0.05) * view;
        Self { vp, inv: vp.inverse(), cam: *cam, rect, unit: 1.0 }
    }
    /// Dasselbe Bild, aber alle Orte zählen in den Achsen eines offenen Prefabs
    pub fn within(cam: &Cam, rect: Rect, f: &Frame) -> Self {
        let world = Self::new(cam, rect);
        if *f == Frame::default() {
            return world;
        }
        let vp = world.vp * Mat4::from(f.matrix());
        let pos = f.into_axes(cam.pos);
        let own = Cam::looking(pos, pos + f.dir_into(cam.forward()), cam.fov);
        let own = Cam { dist: cam.dist / f.scale, ..own };
        Self { vp, inv: vp.inverse(), cam: own, rect, unit: f.scale }
    }
    /// `None` hinter der Kamera
    pub fn at(&self, p: Vec3) -> Option<Pos2> {
        let c = self.vp * p.extend(1.0);
        if c.w < 0.05 {
            return None;
        }
        let (x, y) = (c.x / c.w, c.y / c.w);
        Some(pos2(
            self.rect.left() + (x * 0.5 + 0.5) * self.rect.width(),
            self.rect.top() + (0.5 - y * 0.5) * self.rect.height(),
        ))
    }
    /// Strecke, vor der Kamera abgeschnitten
    pub fn line(&self, a: Vec3, b: Vec3) -> Option<[Pos2; 2]> {
        let depth = |p: Vec3| (p - self.cam.pos).dot(self.cam.forward()) - 0.06 / self.unit;
        let (da, db) = (depth(a), depth(b));
        if da < 0.0 && db < 0.0 {
            return None;
        }
        let cut = a.lerp(b, da / (da - db));
        Some([self.at(if da < 0.0 { cut } else { a })?, self.at(if db < 0.0 { cut } else { b })?])
    }
    /// Strahl durch einen Bildpunkt: Anfang und Richtung
    pub fn ray(&self, p: Pos2) -> (Vec3, Vec3) {
        let x = (p.x - self.rect.left()) / self.rect.width().max(1.0) * 2.0 - 1.0;
        let y = 1.0 - (p.y - self.rect.top()) / self.rect.height().max(1.0) * 2.0;
        let far = self.inv.project_point3(Vec3::new(x, y, 1e-3));
        (self.cam.pos, (far - self.cam.pos).normalize_or(self.cam.forward()))
    }
    /// So viele Meter ist ein Punkt des Bildschirms an dieser Stelle groß
    pub fn metre(&self, p: Vec3) -> f32 {
        let depth = (p - self.cam.pos).dot(self.cam.forward()).max(0.05);
        2.0 * depth * (self.cam.fov.to_radians() * 0.5).tan() / self.rect.height().max(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        let p = Proj::new(&Cam::default(), Rect::from_min_size(pos2(100.0, 50.0), egui::vec2(1600.0, 900.0)));
        let w = Vec3::new(1.0, 0.5, -2.0);
        let s = p.at(w).unwrap();
        let (o, d) = p.ray(s);
        let t = (w - o).dot(d);
        assert!((o + d * t).distance(w) < 1e-2, "{}", (o + d * t).distance(w));
    }
    #[test]
    fn straight_down_is_a_view_too() {
        let c = Cam::looking(Vec3::Y * 20.0, Vec3::ZERO, 55.0);
        let p = Proj::new(&c, Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1600.0, 900.0)));
        let (mid, right) = (p.at(Vec3::ZERO).unwrap(), p.at(Vec3::X).unwrap());
        assert!(mid.distance(pos2(800.0, 450.0)) < 0.5 && right.x > mid.x + 10.0, "{mid:?} {right:?}");
        assert!((c.right() - Vec3::X).length() < 1e-4);
    }
    #[test]
    fn a_prefab_is_seen_where_it_stands() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1600.0, 900.0));
        let f = Frame::new(skald_edit::Spot::new(glam::DVec3::new(1.0, 0.0, -2.0), [35.0, 10.0, 0.0], 2.0), 0.0);
        let (world, own) = (Proj::new(&Cam::default(), rect), Proj::within(&Cam::default(), rect, &f));
        let p = Vec3::new(0.4, 0.5, 0.2);
        let s = own.at(p).unwrap();
        assert!(s.distance(world.at(f.out(p)).unwrap()) < 0.05);
        let (o, d) = own.ray(s);
        assert!((o + d * (p - o).dot(d)).distance(p) < 1e-2);
        // Ein Punkt des Bildschirms ist gleich viele Meter der Welt
        assert!((own.metre(p) * f.scale - world.metre(f.out(p))).abs() < 1e-4);
    }
}

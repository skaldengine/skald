//! Kamera einer 2D-Szene: Mitte und Zoom, dazu wem sie folgt. `World::cam` bekommt denselben Ort, damit Ton und
//! Werkzeuge nichts von 2D wissen müssen.
use crate::world::World;
use glam::{Vec2, Vec3};
use skald_render::{Camera, Fit};
use skald_scene::flat2d::{CanvasDesc, Follow, Style, inside};

/// So weit steht die Kamera vor der Ebene, für Ton und alles, was in 3D misst
const AWAY: f32 = 9.0;

#[derive(Clone, Debug)]
pub struct Eye2 {
    pub at: Vec2,
    pub zoom: f32,
    pub follow: Follow,
    /// Das Ding statt des Namens in `canvas.follow`
    pub who: Option<u32>,
}
impl Eye2 {
    /// Dieselbe Ansicht als gewöhnliche Kamera
    pub fn camera(&self, c: &CanvasDesc) -> Camera {
        camera(self.at, c.height / self.zoom)
    }
    pub fn new(c: &CanvasDesc) -> Self {
        Self { at: c.at.into(), zoom: c.zoom, follow: Follow::default(), who: None }
    }
}
/// Dieselbe Stelle als gewöhnliche Kamera
pub fn camera(at: Vec2, height: f32) -> Camera {
    let mut c = Camera { pos: Vec3::new(at.x, at.y, AWAY), target: at.extend(0.0), ..Default::default() };
    c.fov = (height * 0.5 / AWAY).atan().to_degrees() * 2.0;
    c
}

impl World {
    /// Was zu sehen ist und wie groß die Punkte sind. `detail`: Renderauflösung im glatten Stil
    pub fn fit(&self, zoom: f32, detail: f32, out: [u32; 2]) -> Fit {
        let c = self.flat.as_ref().map(|p| p.desc.canvas.clone()).unwrap_or_default();
        Fit::new(c.style == Style::Pixel, c.height, c.texels, zoom, detail, out)
    }
    pub(super) fn move_eye(&mut self) {
        let Some(p) = &self.flat else { return };
        let (d, mut eye) = (p.desc.canvas.follow.clone(), p.eye.clone());
        let bounds = p.desc.canvas.bounds;
        if let Some(d) = &d {
            let who = eye.who.or_else(|| self.find(&d.who)).and_then(|i| self.get(i));
            if let Some(e) = who {
                let vel = (e.pos - e.prev.w_axis.truncate()).truncate() / self.dt.max(1e-4);
                if self.cut {
                    eye.follow.jump();
                }
                let far = (e.pos.truncate() - eye.at).length() > 40.0;
                if far {
                    eye.follow.jump();
                }
                // Wer weder steht noch fällt, zählt wie einer, der steht
                let mover = e.body2.as_ref().and_then(|b| b.mover.as_ref());
                let ground = mover.is_none_or(|m| m.ground || m.top_down);
                eye.at = eye.follow.step(d, eye.at, e.pos.truncate(), vel, ground, self.dt);
            }
        }
        if let Some(b) = bounds {
            let half = Vec2::from(self.fit(eye.zoom, 1.0, self.ui.size()).size) * 0.5;
            eye.at = inside(eye.at, half, b);
        }
        self.show_eye(eye);
    }
    /// Nahtlos aus einer anderen Szene: Wer jemandem folgt, folgt ihm weiter. Sonst gilt, was in dieser Szene steht
    pub(crate) fn take_eye(&mut self, old: &World, shift: Vec2) {
        let Some(p) = &self.flat else { return };
        let mut eye = p.eye.clone();
        if let Some(o) = old.flat.as_ref().filter(|_| p.desc.canvas.follow.is_some()) {
            eye = Eye2 { at: o.eye.at + shift, who: None, ..o.eye.clone() };
            eye.follow.shift(shift);
        }
        self.show_eye(eye);
    }
    /// Kamera übernehmen, hier und in `cam`
    pub fn show_eye(&mut self, eye: Eye2) {
        let Some(p) = &mut self.flat else { return };
        self.cam = eye.camera(&p.desc.canvas);
        p.eye = eye;
    }
}

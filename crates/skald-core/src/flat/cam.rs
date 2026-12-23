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
    /// Die Dinge statt des Namens in `canvas.follow`. Mehrere: ihre Mitte
    pub who: Vec<u32>,
    /// So viel weiter weg, damit alle zu sehen sind, ab 1
    pub wide: f32,
}
impl Eye2 {
    /// Dieselbe Ansicht als gewöhnliche Kamera
    pub fn camera(&self, c: &CanvasDesc) -> Camera {
        camera(self.at, c.height / self.near())
    }
    /// Zoom, der gerade gilt
    pub fn near(&self) -> f32 {
        self.zoom / self.wide
    }
    pub fn new(c: &CanvasDesc) -> Self {
        Self { at: c.at.into(), zoom: c.zoom, follow: Follow::default(), who: vec![], wide: 1.0 }
    }
}
/// Dieselbe Stelle als gewöhnliche Kamera
pub fn camera(at: Vec2, height: f32) -> Camera {
    let mut c = Camera { pos: Vec3::new(at.x, at.y, AWAY), target: at.extend(0.0), ..Default::default() };
    c.fov = (height * 0.5 / AWAY).atan().to_degrees() * 2.0;
    c
}

impl World {
    /// Was zu sehen ist und wie groß die Punkte sind. `detail`: Renderauflösung im glatten Stil, `out`: Größe des
    /// Bildes, auf einem geteilten Bildschirm die des Teils
    pub fn fit(&self, zoom: f32, detail: f32, out: [u32; 2]) -> Fit {
        let none;
        let c = match &self.flat {
            Some(p) => &p.desc.canvas,
            None => {
                none = CanvasDesc::default();
                &none
            }
        };
        Fit::new(c.style == Style::Pixel, c.height * self.taller(out), c.texels, zoom, detail, out)
    }
    /// Hohe schmale Teile des Bildschirms zeigen mehr nach oben und unten, flache breite weniger, wie `pane_fov`
    fn taller(&self, out: [u32; 2]) -> f32 {
        if self.panes.more.is_empty() {
            return 1.0;
        }
        let form = |s: [u32; 2]| s[0].max(1) as f32 / s[1].max(1) as f32;
        (form(self.ui.size()) / form(out)).sqrt().clamp(0.7, 1.4)
    }
    /// Auf einem geteilten Bildschirm folgt jede Kamera ihren eigenen Dingen
    pub(super) fn move_eye(&mut self) {
        for k in 0..self.panes.count() {
            if let Some(eye) = self.flat.as_ref().and_then(|p| p.eye_of(k)).cloned() {
                let eye = self.follow2(k, eye);
                self.show_eye(k, eye);
            }
        }
    }
    fn follow2(&self, k: usize, mut eye: Eye2) -> Eye2 {
        let Some(p) = &self.flat else { return eye };
        let (c, out) = (&p.desc.canvas, self.pane_size(k, self.ui.size()));
        if let Some(d) = &c.follow {
            let mut who: Vec<_> = eye.who.iter().filter_map(|i| self.get(*i)).collect();
            if who.is_empty() && k == 0 {
                who.extend(self.find(&d.who).and_then(|i| self.get(i)));
            }
            let at = who.iter().map(|e| e.pos.truncate() + e.slip2());
            if let (Some(lo), Some(hi)) = (at.clone().reduce(Vec2::min), at.reduce(Vec2::max)) {
                let to = (lo + hi) * 0.5;
                let cut = if k == 0 { self.cut } else { self.panes.more.get(k - 1).is_some_and(|m| m.1) };
                if cut || (to - eye.at).length() > 40.0 {
                    eye.follow.jump();
                }
                let shown = Vec2::from(self.fit(eye.zoom, 1.0, out).size);
                let need = if who.len() > 1 { ((hi - lo + 2.0 * d.margin) / shown).max_element() } else { 1.0 };
                eye.wide = eye.follow.widen(eye.wide, need.clamp(1.0, d.farthest), self.dt);
                let (mut vel, mut ground) = (Vec2::ZERO, true);
                if let [e] = who[..] {
                    vel = (e.pos - e.prev.w_axis.truncate()).truncate() / self.dt.max(1e-4);
                    let b = e.body2.as_ref();
                    // Eine Berichtigung vom Server ist kein Tempo
                    if let Some(m) = b.filter(|b| b.ahead.is_some()).and_then(|b| b.mover.as_ref()) {
                        vel = m.vel;
                    }
                    // Wer weder steht noch fällt, zählt wie einer, der steht
                    ground = b.and_then(|b| b.mover.as_ref()).is_none_or(|m| m.ground || m.top_down);
                }
                eye.at = eye.follow.step(d, eye.at, to, vel, ground, self.dt);
            }
        }
        if let Some(b) = c.bounds {
            eye.at = inside(eye.at, Vec2::from(self.fit(eye.near(), 1.0, out).size) * 0.5, b);
        }
        eye
    }
    /// Nahtlos aus einer anderen Szene: Wer jemandem folgt, folgt ihm weiter. Sonst gilt, was in dieser Szene steht.
    /// Wem die weiteren Bilder folgen, sagt wieder ein Skript, denn hier heißen alle Dinge anders
    pub(crate) fn take_eye(&mut self, old: &World, shift: Vec2) {
        let Some(p) = &mut self.flat else { return };
        if let Some(o) = old.flat.as_ref().filter(|_| p.desc.canvas.follow.is_some()) {
            let moved = |e: &Eye2| {
                let mut e = Eye2 { at: e.at + shift, who: vec![], ..e.clone() };
                e.follow.shift(shift);
                e
            };
            (p.eye, p.others) = (moved(&o.eye), o.others.iter().map(moved).collect());
        }
        let eye = p.eye.clone();
        self.show_eye(0, eye);
    }
    /// Kamera eines Bildes übernehmen, hier und in `cam`
    pub fn show_eye(&mut self, k: usize, eye: Eye2) {
        let Some(p) = &mut self.flat else { return };
        let cam = eye.camera(&p.desc.canvas);
        let own = if k == 0 { Some(&mut p.eye) } else { p.others.get_mut(k - 1) };
        own.into_iter().for_each(|o| *o = eye.clone());
        self.cam_of(k).into_iter().for_each(|c| *c = cam);
    }
    /// Für jedes Bild eine Kamera. Neue beginnen dort, wo die erste steht, und folgen noch niemandem
    pub(crate) fn match_eyes(&mut self) {
        let count = self.panes.more.len();
        if let Some(p) = &mut self.flat {
            let new = Eye2 { who: vec![], follow: Follow::default(), ..p.eye.clone() };
            p.others.resize(count, new);
        }
    }
    /// Weltpunkt auf den Bildschirm, in den Einheiten der Oberfläche, und ob er im Bild `k` liegt. Nur in 2D, dort liegt
    /// alles vor der Kamera
    pub fn project2(&self, k: usize, at: Vec3) -> Option<(f32, f32, bool, bool)> {
        let eye = self.flat.as_ref()?.eye_of(k)?;
        let [x, y, wide, high] = self.pane(k);
        let size = self.fit(eye.near(), 1.0, self.pane_size(k, self.ui.size())).size;
        let q = (at.truncate() - eye.at) / Vec2::from(size);
        let seen = self.panes.more.is_empty() || q.abs().max_element() < 0.5;
        Some((x + wide * (0.5 + q.x), y + high * (0.5 - q.y), seen, true))
    }
}

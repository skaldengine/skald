//! Rahmen: verschieben, drehen, vergrößern, ausschneiden und ausblenden, was darin gezeichnet wird. Als Tafel steht ein
//! Rahmen in der Welt, wird mit der Entfernung kleiner und verschwindet hinter Wänden.
use crate::ui::Ui;
use glam::{Mat3, Mat4, Vec2, Vec3};
use skald_render::{Camera, UiFrame, View};

/// Eine Tafel in der Welt. `right` und `down` sind so lang wie ein Bildpunkt der Oberfläche
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub pos: Vec3,
    pub right: Vec3,
    pub down: Vec3,
    /// Weicher Rand an Dingen, die davorstehen, in Metern. 0 = immer sichtbar
    pub hide: f32,
}
/// Offener Rahmen
#[derive(Clone, Copy)]
pub struct Frame {
    m: Mat3,
    alpha: f32,
    clip: [f32; 4],
    /// Nummer der Tafel, auf der er liegt
    panel: Option<usize>,
}
const ALL: [f32; 4] = [-1e9, -1e9, 1e9, 1e9];
const FLAT: Frame = Frame { m: Mat3::IDENTITY, alpha: 1.0, clip: ALL, panel: None };

#[derive(Default)]
pub struct Frames {
    open: Vec<(Frame, u32)>,
    done: Vec<Frame>,
    panels: Vec<Panel>,
    scale: f32,
}
impl Frames {
    pub fn begin(&mut self, scale: f32) {
        (self.open, self.done, self.panels, self.scale) = (vec![], vec![], vec![], scale);
    }
    /// Nummer des offenen Rahmens, 0 = keiner
    pub fn now(&self) -> u32 {
        self.open.last().map_or(0, |o| o.1)
    }
    fn top(&self) -> Frame {
        self.open.last().map_or(FLAT, |o| o.0)
    }
    fn enter(&mut self, f: Frame) {
        self.done.push(f);
        self.open.push((f, self.done.len() as u32));
    }
}
impl Ui {
    /// Verschieben, um den Punkt `pivot` vergrößern und drehen (Grad), dazu Deckkraft
    pub fn push(&mut self, by: Vec2, pivot: Vec2, scale: Vec2, turn: f32, alpha: f32) {
        let f = self.frames.top();
        let m = Mat3::from_translation(by + pivot)
            * Mat3::from_angle(turn.to_radians())
            * Mat3::from_scale(scale)
            * Mat3::from_translation(-pivot);
        // Der Ausschnitt gilt in den eigenen Maßen. Gedrehtes schneidet der äußere Rahmen nicht
        let clip = if turn == 0.0 && scale.min_element() > 1e-4 && f.clip != ALL {
            let i = m.inverse();
            let (a, b) = (Vec2::new(f.clip[0], f.clip[1]), Vec2::new(f.clip[2], f.clip[3]));
            let (a, b) = (i.transform_point2(a), i.transform_point2(b));
            [a.x, a.y, b.x, b.y]
        } else {
            ALL
        };
        self.frames.enter(Frame { m: f.m * m, alpha: f.alpha * alpha, clip, panel: f.panel });
    }
    /// Nur zeigen, was in diesem Rechteck liegt
    pub fn clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let mut f = self.frames.top();
        let c = f.clip;
        f.clip = [x.max(c[0]), y.max(c[1]), (x + w).min(c[2]), (y + h).min(c[3])];
        self.frames.enter(f);
    }
    /// Auf eine Tafel in der Welt zeichnen, ihre Mitte ist 0, 0
    pub fn panel(&mut self, p: Panel) {
        self.frames.panels.push(p);
        let panel = Some(self.frames.panels.len() - 1);
        self.frames.enter(Frame { panel, ..FLAT });
    }
    pub fn pop(&mut self) {
        self.frames.open.pop();
    }
    /// Offene Rahmen, zum Aufräumen nach Fehlern
    pub fn depth(&self) -> usize {
        self.frames.open.len()
    }
    /// Rahmen für diese Kamera ausrechnen und mit den Bögen ins Bild geben
    /// `pane`: Teil des Bildschirms, den diese Kamera füllt
    pub fn hand_over(&self, v: &mut View, pane: [f32; 4]) {
        let k = self.frames.scale;
        let half = Vec2::new(pane[2], pane[3]) * 0.5 * k;
        let mid = Vec2::new(pane[0], pane[1]) * k + half;
        let look = view_of(&v.cam);
        let far = half.y / (v.cam.fov.to_radians() * 0.5).tan();
        // Aus Sichtraum auf den Schirm: (x, y, z) → Bildpunkt mal Tiefe, Tiefe
        let lens =
            Mat3::from_cols(Vec3::new(far, 0.0, 0.0), Vec3::new(0.0, -far, 0.0), Vec3::new(-mid.x, -mid.y, -1.0));
        let place = |p: &Panel| {
            let to = Mat3::from_mat4(look);
            lens * Mat3::from_cols(to * p.right, to * p.down, look.transform_point3(p.pos))
        };
        let panels: Vec<Mat3> = self.frames.panels.iter().map(place).collect();
        v.frames = self.frames.done.iter().map(|f| self.placed(f, &panels, k)).collect();
        v.sheets = self.sheets.clone();
    }
    fn placed(&self, f: &Frame, panels: &[Mat3], k: f32) -> UiFrame {
        // Die Zeichen sind schon in Bildpunkte umgerechnet
        let shrink = Mat3::from_scale(Vec2::splat(1.0 / k));
        let m = match f.panel {
            Some(p) => panels[p] * f.m * shrink,
            None => Mat3::from_scale(Vec2::splat(k)) * f.m * shrink,
        };
        let row = |i: usize| m.row(i).to_array();
        UiFrame {
            m: [row(0), row(1), row(2)],
            alpha: f.alpha,
            hide: f.panel.map_or(0.0, |p| self.frames.panels[p].hide),
            pad: 0.0,
            clip: f.clip.map(|c| c * k),
        }
    }
}
/// Dieselbe Sicht wie im Renderer, mit Rollen
fn view_of(c: &Camera) -> Mat4 {
    let ahead = (c.target - c.pos).normalize_or(Vec3::NEG_Z);
    let up = Mat4::from_axis_angle(ahead, c.roll.to_radians()).transform_vector3(Vec3::Y);
    Mat4::look_at_rh(c.pos, c.target, up)
}

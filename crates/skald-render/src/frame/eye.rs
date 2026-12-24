//! Der Blick dieses Bildes: Matrizen, Versatz für die Kantenglättung, Sichtkegel und Maßstab.
use super::Targets;
use crate::{Camera, View, gpu_types::FrameGpu};
use glam::{Mat4, Vec2, Vec3, Vec4};

pub const NEAR: f32 = 0.05;

pub struct Eye {
    pub pos: Vec3,
    pub view: Mat4,
    pub vp: Mat4,
    /// Ohne den Versatz
    pub vp_clean: Mat4,
    pub jitter: Vec2,
    /// Links, rechts, unten, oben, vorn
    pub frustum: [[f32; 4]; 5],
    /// Pixel je Meter in einem Meter Abstand (zwischen Render- und Ausgabeauflösung), geteilt durch den erlaubten Geometriefehler
    pub lod_px: f32,
    /// Dieser Fehler in Pixeln
    pub lod: f32,
    /// Bildgröße und Brennweite in Pixeln
    pub res: Vec2,
    pub focal: f32,
}

/// Der Blick des letzten Bildes
pub struct Last {
    pub vp: Mat4,
    pub inv: Mat4,
    pub cam: Vec3,
    /// Seine Uhr, siehe [`View::time`]
    pub time: f32,
}
impl Default for Last {
    fn default() -> Self {
        Self { vp: Mat4::IDENTITY, inv: Mat4::IDENTITY, cam: Vec3::ZERO, time: f32::NAN }
    }
}
impl Last {
    /// Derselbe Augenblick noch einmal: ein Bild aus vielen Durchgängen oder eine Pause
    pub fn still(&self, v: &View) -> bool {
        v.time == self.time
    }
    /// Sekunden seit dem letzten Bild, nie ganz 0. In einem Augenblick aus vielen Durchgängen vergeht keine Zeit: Sonst
    /// liefe darin das Wasser, und Blätter hätten eine Bewegung, die sie nicht machen
    pub fn passed(&self, v: &View) -> f32 {
        if self.still(v) { 1e-4 } else { v.dt.max(1e-4) }
    }
}

impl Eye {
    /// `lod`: erlaubter Geometriefehler in Pixeln, `n`: Nummer des Bildes, `steps`: Mindestlänge der Versatzfolge
    pub fn new(c: &Camera, t: &Targets, lod: f32, n: u64, steps: u32) -> Self {
        let (rw, rh) = (t.res[0] as f32, t.res[1] as f32);
        let phases = ((t.out[0] as f32 / rw).powi(2) * 8.0).ceil() as u32;
        let ji = (n as u32 % phases.max(steps)) + 1;
        let jitter = Vec2::new(halton(ji, 2) - 0.5, halton(ji, 3) - 0.5);
        let view = c.view();
        // Seitenverhältnis der Ausgabe: Die Renderauflösung ist gerundet, das Bild darf davon nicht breiter werden
        let aspect = t.out[0] as f32 / t.out[1] as f32;
        let mut proj = Mat4::perspective_infinite_reverse_rh(c.fov.to_radians(), aspect, NEAR);
        proj.y_axis.y *= -1.0;
        let vp_clean = proj * view;
        // Versatz in Pixeln: Bildinhalt wandert um +jitter
        let vp = Mat4::from_translation(Vec3::new(jitter.x * 2.0 / rw, jitter.y * 2.0 / rh, 0.0)) * vp_clean;
        let m = vp_clean.transpose();
        let plane = |p: Vec4| (p / p.truncate().length()).to_array();
        let frustum = [
            plane(m.w_axis + m.x_axis),
            plane(m.w_axis - m.x_axis),
            plane(m.w_axis + m.y_axis),
            plane(m.w_axis - m.y_axis),
            plane(m.w_axis - Vec4::W * NEAR),
        ];
        let half = (c.fov.to_radians() * 0.5).tan();
        // Hochskaliert zeigt das Bild mehr, als die Renderauflösung hergibt: die Mitte zwischen beiden
        let lod = lod.max(0.1);
        let lod_px = (rh * t.out[1] as f32).sqrt() / (2.0 * half) / lod;
        let focal = rh / (2.0 * half);
        Self { pos: c.pos, view, vp, vp_clean, jitter, frustum, lod_px, lod, res: Vec2::new(rw, rh), focal }
    }

    /// Kugel mindestens teilweise im Bild?
    pub fn sees(&self, mid: Vec3, r: f32) -> bool {
        self.frustum.iter().all(|p| Vec3::from_slice(p).dot(mid) + p[3] >= -r)
    }

    pub fn fill(&self, d: &mut FrameGpu, last: &Last) {
        d.vp = self.vp.to_cols_array();
        d.vp_clean = self.vp_clean.to_cols_array();
        d.vp_prev = last.vp.to_cols_array();
        d.inv_vp = self.vp.inverse().to_cols_array();
        d.inv_vp_prev = last.inv.to_cols_array();
        d.view = self.view.to_cols_array();
        d.frustum = self.frustum;
        d.cam = self.pos.into();
        d.cam_prev = last.cam.into();
        d.jitter = self.jitter.into();
        d.near = NEAR;
        d.lod_px = self.lod_px;
        d.lod = self.lod;
    }
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}

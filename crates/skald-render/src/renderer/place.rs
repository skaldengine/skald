//! Wo die Welt liegt und wann eine neue beginnt: Was sich der Renderer über Orte gemerkt hat, zieht mit um oder geht.
use crate::Renderer;
use glam::{Mat4, Vec3};

impl Renderer {
    /// Die Welt liegt ab jetzt um `by` verschoben. Alles, was sich der Renderer über Orte gemerkt hat, zieht mit um:
    /// Das nächste Bild schließt ohne Schnitt an.
    pub fn shift(&mut self, by: Vec3) {
        self.each_pane(|r| {
            r.last.vp *= Mat4::from_translation(-by);
            r.last.inv = Mat4::from_translation(by) * r.last.inv;
            r.last.cam += by;
            if r.is_3d() {
                r.passes.shift(by);
            }
        });
        self.effects.iter_mut().for_each(|e| e.shift(by));
        self.levels.shift(by);
        self.origin += by;
        self.res.shift_skinned(by);
    }
    /// Neue Szene mit einem Schnitt
    pub fn restart(&mut self) {
        self.origin = Vec3::ZERO;
        self.each_pane(|r| r.trail_fresh = true);
        self.forget_light();
    }
    /// Gemerktes Licht der Welt verwerfen, für jede Kamera
    pub(crate) fn forget_light(&mut self) {
        self.each_pane(|r| {
            if r.is_3d() {
                r.passes.rays.iter_mut().for_each(|r| r.indirect.forget());
            }
        });
    }
}

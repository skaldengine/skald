//! Weiche Körper zur Laufzeit: fester und weicher, aufgepumpt und ausgelassen, Beulen wieder heraus.
use super::Phys;

impl Phys {
    /// `firm` in Pa, `air`: angestrebter Rauminhalt gegen den am Anfang, 1 = nichts drückt. `None` bleibt, wie es ist
    pub fn firm_flesh(&mut self, id: u32, firm: Option<f32>, air: Option<f32>) -> bool {
        let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) else { return false };
        if let Some(f) = firm {
            b.material_mut().young_modulus = f.max(100.0);
        }
        if let Some(a) = air {
            let a = a.clamp(0.1, 3.0);
            b.set_volume_factor(a);
            // Ohne Druck von innen rechnet niemand den Rauminhalt aus
            b.enable_volume_preservation(a != 1.0);
        }
        b.wake_up();
        true
    }
    /// Alle Beulen gehen wieder auf
    pub fn unbend_flesh(&mut self, id: u32) {
        if let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) {
            b.reset_plasticity();
            b.wake_up();
        }
    }
}

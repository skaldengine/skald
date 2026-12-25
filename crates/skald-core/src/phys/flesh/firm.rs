use super::Phys;

impl Phys {
    pub fn firm_flesh(&mut self, id: u32, firm: Option<f32>, air: Option<f32>) -> bool {
        let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) else { return false };
        if let Some(f) = firm {
            b.material_mut().young_modulus = f.max(100.0);
        }
        if let Some(a) = air {
            let a = a.clamp(0.1, 3.0);
            b.set_volume_factor(a);
            b.enable_volume_preservation(a != 1.0);
        }
        b.wake_up();
        true
    }
    pub fn unbend_flesh(&mut self, id: u32) {
        if let Some(b) = self.flesh.get(&id).and_then(|f| self.w.soft_bodies.get_mut(f.body)) {
            b.reset_plasticity();
            b.wake_up();
        }
    }
}

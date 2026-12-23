//! Die ganze Physik merken und zurückholen: für Netzspiele, die ein paar Bilder zurückspringen und neu rechnen.
use super::Phys;
use rapier3d::prelude::PhysicsWorld;

/// Stand der Physik in einem Augenblick. Rechnet man von hier aus weiter, kommt immer dasselbe heraus
pub struct Kept(Phys);

fn world(w: &PhysicsWorld) -> PhysicsWorld {
    PhysicsWorld {
        gravity: w.gravity,
        integration_parameters: w.integration_parameters,
        islands: w.islands.clone(),
        broad_phase: w.broad_phase.clone(),
        narrow_phase: w.narrow_phase.clone(),
        bodies: w.bodies.clone(),
        colliders: w.colliders.clone(),
        impulse_joints: w.impulse_joints.clone(),
        multibody_joints: w.multibody_joints.clone(),
        soft_bodies: w.soft_bodies.clone(),
        // Nur Arbeitsspeicher, darin steht nichts, was bis zum nächsten Schritt gilt
        ..Default::default()
    }
}
impl Phys {
    /// Alles außer den Formen der Modelle, die sich nie ändern
    fn copy(&self) -> Phys {
        Phys {
            w: world(&self.w),
            bodies: self.bodies.clone(),
            fixed: self.fixed.clone(),
            meshes: Default::default(),
            rules: self.rules.clone(),
            joints: self.joints.clone(),
            apart: self.apart.clone(),
            men: self.men.clone(),
            limbs: self.limbs.clone(),
            others: self.others,
            cars: self.cars.clone(),
            ear: Default::default(),
            heard: self.heard.clone(),
            soil: self.soil.clone(),
            moved: self.moved.clone(),
            rolled: self.rolled.clone(),
            span: self.span,
            threads: self.threads,
            stirred: self.stirred.clone(),
            touched: self.touched.clone(),
            hulls: self.hulls.clone(),
            adrift: self.adrift.clone(),
            ruins: self.ruins.clone(),
            flesh: self.flesh.clone(),
        }
    }
    pub fn keep(&self) -> Kept {
        Kept(self.copy())
    }
    /// Zurück zu einem gemerkten Stand. Er bleibt erhalten und lässt sich mehrmals holen
    pub fn back(&mut self, k: &Kept) {
        let meshes = std::mem::take(&mut self.meshes);
        *self = Phys { meshes, ..k.0.copy() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{phys::tests::boxed, scene::ColliderDesc};
    use glam::{Quat, Vec3};
    fn places(p: &Phys) -> Vec<[u32; 7]> {
        let all = p.bodies.values().map(|h| {
            let b = &p.w.bodies[*h];
            let (t, r) = (b.translation(), b.rotation());
            [t.x, t.y, t.z, r.x, r.y, r.z, r.w].map(f32::to_bits)
        });
        all.collect()
    }
    #[test]
    fn the_same_steps_from_a_kept_state_give_the_same_bits() {
        let mut p = Phys::default();
        boxed(&mut p, 1, Vec3::NEG_Y, Vec3::new(20.0, 1.0, 20.0));
        let d = ColliderDesc { shape: "box".into(), size: vec![0.2, 0.25, 0.3], ..Default::default() };
        for i in 0..60u32 {
            let at = Vec3::new((i % 4) as f32 * 0.5, 0.4 + (i / 4) as f32 * 0.6, (i % 3) as f32 * 0.35);
            p.dynamic(10 + i, &d, "", at, Quat::from_rotation_y(i as f32), Vec3::ONE, 12.0).unwrap();
        }
        let run = |p: &mut Phys, n: usize| (0..n).for_each(|_| p.step(1.0 / 60.0, |_, _, _| {}));
        run(&mut p, 40);
        let kept = p.keep();
        run(&mut p, 90);
        let first = places(&p);
        for _ in 0..2 {
            p.back(&kept);
            assert!(places(&p) != first);
            run(&mut p, 90);
            assert!(places(&p) == first, "going back changes what happens next");
        }
    }
}

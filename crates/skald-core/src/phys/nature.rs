//! Eigenheiten eines Körpers: wie ihn die Schwere zieht, was ihn bremst, wohin er sich nicht bewegen kann, wo sein
//! Schwerpunkt liegt und ob seine Fläche läuft wie ein Förderband.
use super::{Moved, Phys, v};
use crate::scene::ColliderDesc;
use anyhow::{Result, bail};
use glam::{Quat, Vec3};
use rapier3d::prelude::*;

/// Luft bremst ein wenig, je s
const DRAG: (f32, f32) = (0.15, 0.4);

pub(super) fn locks(words: &[String]) -> Result<LockedAxes> {
    let mut out = LockedAxes::empty();
    for w in words {
        out |= match &w[..] {
            "x" => LockedAxes::TRANSLATION_LOCKED_X,
            "y" => LockedAxes::TRANSLATION_LOCKED_Y,
            "z" => LockedAxes::TRANSLATION_LOCKED_Z,
            "turn" => LockedAxes::ROTATION_LOCKED,
            "turn_x" => LockedAxes::ROTATION_LOCKED_X,
            "turn_y" => LockedAxes::ROTATION_LOCKED_Y,
            "turn_z" => LockedAxes::ROTATION_LOCKED_Z,
            x => bail!("collider.lock: '{x}' is not an axis. Allowed: x, y, z, turn, turn_x, turn_y, turn_z"),
        };
    }
    Ok(out)
}
/// Einem losen Körper vor dem Aufstellen seine Eigenheiten geben
pub(super) fn body(b: RigidBodyBuilder, d: &ColliderDesc) -> Result<RigidBodyBuilder> {
    Ok(b.linear_damping(d.drag.unwrap_or(DRAG.0))
        .angular_damping(d.spin_drag.unwrap_or(DRAG.1))
        .gravity_scale(d.gravity.unwrap_or(1.0))
        .locked_axes(locks(&d.lock)?))
}
/// Masse und ihr Schwerpunkt. Ohne Angabe liegt er dort, wo er bei dieser Form liegt
pub(super) fn weight(shape: &SharedShape, d: &ColliderDesc, scale: Vec3, mass: f32) -> MassProperties {
    let mut m = shape.mass_properties(1.0);
    m.set_mass(mass, true);
    if let Some(c) = d.center {
        m.local_com = v((c - d.offset) * scale);
    }
    m
}
impl Phys {
    /// Dieselben Eigenheiten einem Körper geben, der schon dasteht
    pub fn change_nature(&mut self, id: u32, d: &ColliderDesc, scale: Vec3, mass: f32) -> Result<()> {
        let axes = locks(&d.lock)?;
        self.set_belt(id, d.belt);
        let Some(h) = self.bodies.get(&id).copied() else { return Ok(()) };
        self.free_far(h);
        let Some(b) = self.w.bodies.get_mut(h) else { return Ok(()) };
        b.set_linear_damping(d.drag.unwrap_or(DRAG.0));
        b.set_angular_damping(d.spin_drag.unwrap_or(DRAG.1));
        b.set_gravity_scale(d.gravity.unwrap_or(1.0), true);
        b.set_locked_axes(axes, true);
        let first = b.colliders().first().copied();
        if !self.reweigh(id, d, scale)
            && let Some(c) = first.and_then(|c| self.w.colliders.get_mut(c))
        {
            let m = weight(&c.shared_shape().clone(), d, scale, mass);
            c.set_mass_properties(m);
        }
        Ok(())
    }
    /// Eine Fläche, die läuft: `way` in m/s in den Achsen ihres Dings
    pub(super) fn set_belt(&mut self, id: u32, way: Option<Vec3>) {
        let now = self.apart.belts.get(&id).copied();
        let way = way.filter(|w| *w != Vec3::ZERO);
        let Some(h) = self.face(id).filter(|_| now != way) else { return };
        match way {
            Some(w) => self.apart.belts.insert(id, w),
            None => self.apart.belts.remove(&id),
        };
        if let Some(c) = self.w.colliders.get_mut(h) {
            let mut hooks = c.active_hooks();
            hooks.set(ActiveHooks::MODIFY_SOLVER_CONTACTS, way.is_some());
            c.set_active_hooks(hooks);
        }
        // Was darauf liegt, schläft vielleicht
        let on: Vec<ColliderHandle> =
            self.w.narrow_phase.contact_pairs_with(h).flat_map(|p| [p.collider1, p.collider2]).collect();
        for b in on.iter().filter_map(|c| self.w.colliders.get(*c)?.parent()).collect::<Vec<_>>() {
            if let Some(b) = self.w.bodies.get_mut(b).filter(|b| b.is_dynamic()) {
                b.wake_up(true);
            }
        }
    }
    /// Wie ein Band jemanden trägt, der auf ihm steht: als wäre es in diesem Bild ein Stück gefahren
    pub fn belt(&self, id: u32) -> Option<Moved> {
        let way = self.apart.belts.get(&id)?;
        let handle = self.face(id)?;
        let q = turn(self.w.colliders.get(handle)?);
        let to = (Vec3::ZERO, Quat::IDENTITY);
        Some(Moved { handle, id, from: (q * *way * -self.span, Quat::IDENTITY), to })
    }
    /// Drehmoment mal Zeit auf ein loses Ding, Nm·s
    pub fn twist(&mut self, id: u32, j: Vec3) {
        if !super::sane::sound("a torque on", id, &[j]) {
            return;
        }
        let Some(h) = self.trunk(id) else { return };
        self.free_far(h);
        if let Some(b) = self.w.bodies.get_mut(h) {
            b.apply_torque_impulse(v(j), true);
        }
    }
}
pub(super) fn turn(c: &Collider) -> Quat {
    let r = c.rotation();
    Quat::from_xyzw(r.x, r.y, r.z, r.w)
}

#[cfg(test)]
mod tests {
    use super::{super::g, *};
    fn ball(p: &mut Phys, id: u32, at: Vec3, d: ColliderDesc) {
        let d = ColliderDesc { shape: "box".into(), size: vec![0.2, 0.2, 0.2], ..d };
        p.dynamic(id, &d, "", at, Quat::IDENTITY, Vec3::ONE, 5.0).unwrap();
    }
    fn run(p: &mut Phys, secs: f32) {
        (0..(secs * 60.0) as usize).for_each(|_| p.step(1.0 / 60.0, |_, _, _| {}));
    }
    fn at(p: &Phys, id: u32) -> Vec3 {
        g(p.w.bodies[p.bodies[&id]].translation())
    }
    #[test]
    fn a_balloon_rises_and_a_locked_thing_stays_on_its_line() {
        let mut p = Phys::default();
        ball(&mut p, 1, Vec3::ZERO, ColliderDesc { gravity: Some(-0.2), ..Default::default() });
        ball(&mut p, 2, Vec3::X * 5.0, ColliderDesc { lock: vec!["y".into(), "turn".into()], ..Default::default() });
        p.kick(2, Vec3::new(0.0, 20.0, 10.0), Some(Vec3::new(5.0, 0.2, 0.2)));
        run(&mut p, 1.0);
        assert!(at(&p, 1).y > 0.6);
        let b = at(&p, 2);
        assert!(b.y.abs() < 1e-3 && b.z > 1.0 && p.motion(2).unwrap().1.length() < 1e-3, "{b}");
        assert!(locks(&["up".into()]).is_err());
    }
    #[test]
    fn a_belt_carries_what_lies_on_it() {
        let mut p = Phys::default();
        let d = ColliderDesc { shape: "box".into(), size: vec![1.0, 0.1, 20.0], ..Default::default() };
        // Quer gestellt: Das Band läuft in seinen eigenen Achsen
        let q = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        p.fixed(9, &d, "", Vec3::ZERO, q, Vec3::ONE).unwrap();
        ball(&mut p, 1, Vec3::Y * 0.31, Default::default());
        run(&mut p, 3.0);
        assert!(at(&p, 1).length() < 0.4);
        p.change_nature(9, &ColliderDesc { belt: Some(Vec3::Z * 1.5), ..d.clone() }, Vec3::ONE, 0.0).unwrap();
        run(&mut p, 3.0);
        let b = at(&p, 1);
        assert!((3.0..4.6).contains(&b.x) && b.z.abs() < 0.2, "{b}");
        p.begin(0.1);
        assert!((p.belt(9).unwrap().carry(Vec3::ZERO) - Vec3::X * 0.15).length() < 1e-4);
        p.change_nature(9, &d, Vec3::ONE, 0.0).unwrap();
        run(&mut p, 1.0);
        assert!(p.motion(1).unwrap().0.length() < 0.05 && p.belt(9).is_none());
    }
    #[test]
    fn a_low_centre_of_mass_rights_a_thing() {
        let up = |center: Option<Vec3>| {
            let mut p = Phys::default();
            let floor = ColliderDesc { shape: "box".into(), size: vec![9.0, 0.5, 9.0], ..Default::default() };
            p.fixed(9, &floor, "", Vec3::Y * -0.5, Quat::IDENTITY, Vec3::ONE).unwrap();
            let d = ColliderDesc { shape: "sphere".into(), size: vec![0.3], center, ..Default::default() };
            p.dynamic(1, &d, "", Vec3::Y * 0.3, Quat::from_rotation_x(1.2), Vec3::ONE, 5.0).unwrap();
            run(&mut p, 8.0);
            let r = *p.w.bodies[p.bodies[&1]].rotation();
            (Quat::from_xyzw(r.x, r.y, r.z, r.w) * Vec3::Y).y
        };
        assert!(up(Some(Vec3::Y * -0.2)) > 0.95 && up(None) < 0.6);
    }
}

//! Teile der Karosserie: erst fest, dann schief, dann liegen sie auf der Straße.
use crate::{
    scene::ColliderDesc,
    world::{Body, World},
};
use glam::{Mat4, Quat, Vec3};
use skald_drive::desc::PartDesc;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Hold {
    Fast,
    /// Hängt schief, mit Drehung und Versatz
    Askew(Quat, Vec3),
    Off,
}
#[derive(Clone, Debug)]
pub struct Part {
    pub desc: PartDesc,
    pub thing: u32,
    pub hold: Hold,
}
impl Part {
    pub fn new(d: &PartDesc, thing: u32) -> Self {
        Self { desc: d.clone(), thing, hold: Hold::Fast }
    }
    fn at(&self, pos: Vec3, rot: Quat) -> (Vec3, Quat) {
        let (q, off) = match self.hold {
            Hold::Askew(q, off) => (q, off),
            _ => (Quat::IDENTITY, Vec3::ZERO),
        };
        // Es dreht sich um seine eigene Mitte
        let m = self.desc.middle;
        (pos + rot * (self.desc.at + m + off - q * m), rot * q)
    }
    pub(super) fn show(&self, w: &mut World, pos: Vec3, rot: Quat, seen: bool) {
        if self.hold == Hold::Off {
            return;
        }
        let (at, turn) = self.at(pos, rot);
        if w.stands(self.thing, at, turn, seen) {
            return;
        }
        if let Some(e) = w.get_mut(self.thing) {
            (e.pos, e.rot, e.visible) = (at, turn, seen);
        }
    }
    /// Stoß von `speed` m/s auf seiner Seite. true: gerade abgegangen
    pub(super) fn strike(&mut self, w: &mut World, speed: f32, side: Vec3, vel: Vec3, spin: Vec3, dice: f32) -> bool {
        if self.hold == Hold::Off || self.thing == 0 {
            return false;
        }
        let holds = if self.hold == Hold::Fast { self.desc.holds } else { self.desc.holds * 0.6 };
        if speed < holds {
            if speed > holds * 0.45 {
                let (a, b) = ((dice - 0.5) * 0.16, (dice * 7.3).fract() - 0.5);
                let turn = Quat::from_rotation_z(a) * Quat::from_rotation_y(b * 0.1) * Quat::from_rotation_x(b * 0.08);
                self.hold = Hold::Askew(turn, Vec3::new(0.0, -0.03 - 0.05 * dice, 0.0));
            }
            return false;
        }
        self.hold = Hold::Off;
        let Some(e) = w.get_mut(self.thing) else { return false };
        e.pos += side * 0.12 + Vec3::Y * 0.05;
        if self.free(w) {
            let kick = side * (1.0 + speed * 0.25) + Vec3::Y * (1.2 + 2.0 * dice);
            w.phys.impulse(self.thing, vel * 0.8 + kick, spin + Vec3::new(dice * 6.0 - 3.0, 2.0, 4.0 - dice * 8.0));
        }
        true
    }
    /// Aus einem Spielstand: Es liegt schon dort, oder jemand hat es weggeräumt
    pub(super) fn lay(&self, w: &mut World, at: Option<(Vec3, Quat)>) {
        let Some((pos, rot)) = at else { return w.remove(self.thing) };
        if let Some(e) = w.get_mut(self.thing) {
            (e.pos, e.rot) = (pos, rot);
            e.prev = e.xform();
        }
        self.free(w);
    }
    /// Von jetzt an trägt es ein eigener Körper
    fn free(&self, w: &mut World) -> bool {
        let Some(i) = w.index(self.thing) else { return false };
        let desc = Arc::new(ColliderDesc {
            shape: "box".into(),
            size: self.desc.half.to_array().into(),
            offset: self.desc.middle,
            ..Default::default()
        });
        let e = &mut w.entities[i];
        let at = (e.pos, e.rot, e.scale);
        e.body = Some(Body { desc: desc.clone(), mass: self.desc.mass, on: true, at, rode: (at.0, at.1) });
        w.phys.dynamic(self.thing, &desc, "", at.0, at.1, at.2, self.desc.mass).is_ok()
    }
    pub(super) fn mend(&mut self, w: &mut World) {
        self.hold = Hold::Fast;
        w.phys.remove(self.thing);
        if let Some(e) = w.get_mut(self.thing) {
            e.body = None;
            e.prev = Mat4::IDENTITY;
        }
    }
}

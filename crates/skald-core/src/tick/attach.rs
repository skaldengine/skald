use crate::{
    anim::Grasp,
    scene::{object::Place, quat_deg},
    world::{AttachTo, Char, World},
};
use anyhow::{Context, Result, ensure};
use glam::{Mat3, Mat4, Quat, Vec3};

const BACK: (Vec3, Vec3) = (Vec3::new(0.17, 0.26, 0.185), Vec3::new(-0.52, -0.85, 0.03));

impl Char {
    fn stowed(&self) -> (Vec3, Quat) {
        let (_, hand, at) = self.anim.weapon[1].to_scale_rotation_translation();
        let k = self.stow * self.stow * (3.0 - 2.0 * self.stow);
        let Some(b) = self.anim.rig.bone("chest") else { return (at, hand) };
        let ((q, p), u) = (self.anim.global[b], self.anim.rig.unit());
        let (x, y) = (BACK.1.normalize(), Vec3::Z);
        let rot = q * Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        let over = q * Vec3::new(0.30, 0.10, 0.0) * (k * (1.0 - k) * 4.0) * u;
        (at.lerp(p + q * BACK.0 * u, k) + over, hand.slerp(rot, k))
    }
    fn rest(&self, socket: AttachTo) -> Option<Vec3> {
        let rig = &self.anim.rig;
        let bone = match socket {
            AttachTo::Root | AttachTo::Fixed => None,
            AttachTo::Hand(k) => rig.bone(["hand_l", "hand_r"].get(k)?),
            AttachTo::Bone(b) => Some(b),
        };
        rig.bind.get(bone?).copied()
    }
    pub(crate) fn socket(&self, socket: AttachTo, figure: Place) -> Option<(Vec3, Quat)> {
        if !self.anim.is_posed() {
            let at = figure.below(Place::at(self.rest(socket)?));
            return Some((at.pos, at.rot));
        }
        match socket {
            AttachTo::Root | AttachTo::Fixed => None,
            AttachTo::Hand(1) if self.stow > 0.0 => Some(self.stowed()),
            AttachTo::Hand(k) => self.anim.weapon.get(k).map(|m| {
                let (_, rot, pos) = m.to_scale_rotation_translation();
                (pos, rot)
            }),
            AttachTo::Bone(b) => self.anim.global.get(b).map(|(rot, pos)| (*pos, *rot)),
        }
    }
}

impl World {
    pub fn wield(&mut self, who: u32, item: u32) {
        let Some(w) = self.get(who).and_then(|e| e.char.as_ref()).and_then(|c| c.desc.weapon.clone()) else { return };
        if self.get(item).is_none() {
            return;
        }
        let local = Place { pos: w.offset, rot: quat_deg(w.rot), scale: Vec3::splat(w.scale) };
        if let Err(e) = self.hang_below(item, Some(who), local, AttachTo::Hand(1)) {
            log::warn!("this weapon stays where it is: {e:#}");
        }
    }
    pub fn hang_on(&mut self, item: u32, parent: u32, bone: Option<&str>, off: Vec3, rot: Vec3) -> Result<()> {
        ensure!(item != parent, "e:attach: an entity cannot hang on itself, name another one");
        let to = match bone {
            Some("weapon") => {
                self.wield(parent, item);
                return Ok(());
            }
            None => AttachTo::Fixed,
            Some("hand_r" | "hand") => AttachTo::Hand(1),
            Some("hand_l" | "hand_left") => AttachTo::Hand(0),
            Some(b) => {
                let b = b.strip_prefix("bone:").unwrap_or(b);
                let bone = self.get(parent).and_then(|e| e.char.as_ref()).and_then(|c| c.anim.rig.bone(b));
                AttachTo::Bone(bone.with_context(|| format!("there is no bone '{b}'"))?)
            }
        };
        let Some(scale) = self.get(item).filter(|_| self.get(parent).is_some()).map(|e| e.scale) else { return Ok(()) };
        self.hang_below(item, Some(parent), Place { pos: off, rot: quat_deg(rot.into()), scale }, to)
    }
    pub(crate) fn carry(&mut self) {
        self.settle();
        for k in 0..self.tree.hands().len() {
            self.close_hand(self.tree.hands()[k]);
        }
    }
    fn close_hand(&mut self, item: u32) {
        let link = self.tree.link(item);
        let (Some(who), AttachTo::Hand(k)) = (link.parent, link.socket) else { return };
        let Some(c) = self.get(who).and_then(|p| p.char.as_ref()).filter(|_| k < 2) else { return };
        if k == 1 && c.stow >= 0.5 {
            return;
        }
        let Some(model) = self.get(item).map(|e| &e.model) else { return };
        let old = &c.anim.side.held[k];
        let mut new = None;
        let what = match c.desc.weapon.as_ref().and_then(|w| w.fist) {
            Some(much) => Grasp::Fist(much),
            None if !c.anim.rig.has_fingers() => Grasp::Fist(0.85),
            None => {
                let round = if old.0 == *model && old.1.is_some() {
                    old.1
                } else {
                    let Place { pos, rot, scale } = link.local;
                    let r = self.grasps.round(model, &Mat4::from_scale_rotation_translation(scale, rot, pos));
                    new = Some((model.clone(), r));
                    r
                };
                round.filter(|r| *r > 0.0).map_or(Grasp::Fist(0.85), Grasp::Round)
            }
        };
        let Some(c) = self.get_mut(who).and_then(|p| p.char.as_mut()) else { return };
        if let Some(n) = new {
            c.anim.side.held[k] = n;
        }
        c.anim.side.fists.hold(k, what);
    }
}

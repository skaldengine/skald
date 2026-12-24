//! Angehängtes: Waffen in der Hand, Dinge an Knochen. Folgt in jedem Bild seinem Träger.
use crate::{
    anim::Grasp,
    scene::quat_deg,
    world::{Attach, AttachTo, Char, HANGS, World},
};
use anyhow::{Context, Result, ensure};
use glam::{Mat3, Mat4, Quat, Vec3};

/// Griff und Klinge auf dem Rücken, von der Brust aus: schräg über die rechte Schulter
const BACK: (Vec3, Vec3) = (Vec3::new(0.17, 0.26, 0.185), Vec3::new(-0.52, -0.85, 0.03));

impl Char {
    /// Waffe auf dem Weg zwischen Hand und Rücken
    fn stowed(&self) -> Mat4 {
        let k = self.stow * self.stow * (3.0 - 2.0 * self.stow);
        let Some(b) = self.anim.rig.bone("chest") else { return self.anim.weapon[1] };
        let ((q, p), u) = (self.anim.global[b], self.anim.rig.unit());
        let (x, y) = (BACK.1.normalize(), Vec3::Z);
        let rot = q * Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        let (_, hand, at) = self.anim.weapon[1].to_scale_rotation_translation();
        // Über die Schulter, nicht durch den Kopf
        let over = q * Vec3::new(0.30, 0.10, 0.0) * (k * (1.0 - k) * 4.0) * u;
        Mat4::from_rotation_translation(hand.slerp(rot, k), at.lerp(p + q * BACK.0 * u, k) + over)
    }
}

impl World {
    /// Gegenstand in die rechte Hand geben.
    pub fn wield(&mut self, who: u32, item: u32) {
        let Some(w) = self.get(who).and_then(|e| e.char.as_ref()).and_then(|c| c.desc.weapon.clone()) else { return };
        let local = Mat4::from_scale_rotation_translation(Vec3::splat(w.scale), quat_deg(w.rot), w.offset);
        if let Some(e) = self.get_mut(item) {
            e.attach = Some(Attach { parent: who, to: AttachTo::Hand(1), local });
        }
    }
    /// `item` an `parent` hängen, an einen Knochen, `hand`, `hand_links` oder als `weapon`, mit Versatz und Drehung in
    /// Grad
    pub fn hang_on(&mut self, item: u32, parent: u32, bone: Option<&str>, off: Vec3, rot: Vec3) -> Result<()> {
        ensure!(item != parent, "e:attach: an entity cannot hang on itself, name another one");
        let to = match bone {
            Some("weapon") => {
                self.wield(parent, item);
                return Ok(());
            }
            None => AttachTo::Root,
            Some("hand") => AttachTo::Hand(1),
            Some("hand_links") => AttachTo::Hand(0),
            Some(b) => {
                let bone = self.get(parent).and_then(|e| e.char.as_ref()).and_then(|c| c.anim.rig.bone(b));
                AttachTo::Bone(bone.with_context(|| format!("there is no bone '{b}'"))?)
            }
        };
        if let Some(e) = self.get_mut(item) {
            let local = Mat4::from_scale_rotation_translation(e.scale, quat_deg(rot.into()), off);
            e.attach = Some(Attach { parent, to, local });
        }
        Ok(())
    }
    /// Angehängtes folgt seinem Träger. Steht beides still, etwa ein Haus aus vielen Teilen, kostet es nur den Blick auf
    /// die Marken und gilt auch nicht als angefasst
    pub fn follow(&mut self) {
        let all = self.entities.following();
        let mut k = 0;
        while let Some(i) = self.entities.next(k, HANGS) {
            k = i + 1;
            let Some(a) = &self.entities[i].attach else { continue };
            let Some(at) = self.entities.at(a.parent) else { continue };
            let p = &self.entities[at];
            // Eine Haltung ändert sich auch, ohne dass jemand die Figur versetzt
            if !all && p.char.is_none() && !self.entities.is_touched(i) && !self.entities.is_touched(at) {
                continue;
            }
            let a = a.clone();
            let s = Mat4::from_scale(Vec3::splat(p.scale.x));
            let base = match (&p.char, a.to) {
                (Some(c), AttachTo::Hand(1)) if c.stow > 0.0 => c.stowed() * s,
                (Some(c), AttachTo::Hand(k)) => c.anim.weapon[k] * s,
                // Die Nummer kann aus einem alten Spielstand oder von einem anderen Rechner kommen
                (Some(c), AttachTo::Bone(b)) => match c.anim.global.get(b) {
                    Some((q, at)) => Mat4::from_rotation_translation(*q, *at) * s,
                    None => p.xform(),
                },
                _ => p.xform(),
            };
            let (sc, q, t) = (base * a.local).to_scale_rotation_translation();
            let e = &self.entities[i];
            if (e.scale, e.rot, e.pos) != (sc, q, t) {
                let e = &mut self.entities[i];
                (e.scale, e.rot, e.pos) = (sc, q, t);
            }
            if let AttachTo::Hand(k) = a.to {
                self.close_hand(i, &a, k);
            }
        }
    }
    /// Um den Griff des Dings `i` in Hand `k` schließen sich die Finger
    fn close_hand(&mut self, i: usize, a: &Attach, k: usize) {
        let Some(c) = self.get(a.parent).and_then(|p| p.char.as_ref()) else { return };
        if k == 1 && c.stow >= 0.5 {
            return;
        }
        let (model, old) = (&self.entities[i].model, &c.anim.side.held[k]);
        let mut new = None;
        let what = match c.desc.weapon.as_ref().and_then(|w| w.fist) {
            Some(much) => Grasp::Fist(much),
            // Wer keine einzelnen Finger hat, für den misst niemand
            None if !c.anim.rig.has_fingers() => Grasp::Fist(0.85),
            None => {
                let round = if old.0 == *model && old.1.is_some() {
                    old.1
                } else {
                    let r = self.grasps.round(model, &a.local);
                    new = Some((model.clone(), r));
                    r
                };
                round.filter(|r| *r > 0.0).map_or(Grasp::Fist(0.85), Grasp::Round)
            }
        };
        let Some(c) = self.get_mut(a.parent).and_then(|p| p.char.as_mut()) else { return };
        if let Some(n) = new {
            c.anim.side.held[k] = n;
        }
        c.anim.side.fists.hold(k, what);
    }
}

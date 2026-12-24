//! Seile, an denen jemand hängt, und freie: einmal je Bild, wenn alle Figuren an ihrem Ort sind.
use super::cord::Load;
use crate::{
    phys::Touch,
    world::{CHAR, CLIMB, Entity, World},
};
use glam::{Quat, Vec3};
use std::cmp::Ordering;

impl World {
    /// Ein Seil zieht erst mit, wenn alle, die daran hängen, an ihrem neuen Ort sind
    pub(super) fn haul(&mut self, id: u32, load: Load) {
        if let Some(c) = self.get_mut(id).and_then(|e| e.rope.as_mut()) {
            c.hang(load);
        }
    }
    /// Hängt diese Figur noch an diesem Seil?
    fn hangs_on(&self, who: u32, rope: u32) -> bool {
        self.get(who).and_then(|e| e.char.as_ref()?.travel.as_ref()?.rope()) == Some(rope)
    }
    /// Seile folgen denen, die an ihnen hängen, freie schwingen aus. Danach folgen die Modelle ihren Punkten
    pub(crate) fn move_ropes(&mut self, wind: Vec3) {
        let far = if self.others.follows() { self.far_climbers() } else { vec![] };
        let mut from = 0;
        while let Some(k) = self.entities.next(from, CLIMB) {
            from = k + 1;
            let Some(mut c) = self.entities[k].rope.take() else { continue };
            let e = &self.entities[k];
            let (at, id) = (e.pos, e.id);
            let feel = Touch { phys: &self.phys, height: self.height.as_deref(), own: id };
            c.on.retain(|l| self.hangs_on(l.who, id));
            far.iter().filter(|f| f.0 == id).for_each(|f| c.hang(f.1));
            if !c.on.is_empty() || at.distance(self.eye(at)) < 80.0 {
                c.step(at, wind, self.dt, &feel);
            } else {
                // Auch der Server ohne Bild muss wissen, wo ein Seil hängt
                c.far(at, self.dt, &feel);
            }
            self.entities[k].rope = Some(c);
        }
    }
    /// Wen der Server an einem Seil zeigt, und an welchem. Woran er hängt, verrät nur seine Haltung
    fn far_climbers(&self) -> Vec<(u32, Load)> {
        let one = |e: &Entity| {
            let c = e.char.as_ref()?;
            let own = c.travel.as_ref().is_some_and(|t| t.attached());
            let clip = c.anim.running().filter(|_| !own)?.name;
            let throws = clip == "tr_throw";
            if !throws && !matches!(clip, "tr_rope" | "tr_swing") {
                return None;
            }
            let s = c.anim.rig.unit() * e.scale.x;
            let body = Quat::from_rotation_y(c.yaw.to_radians()) * c.marks.lean?;
            let up = body * Vec3::Y;
            let hand = e.pos + c.slip + (Vec3::Y * 0.96 + up * 0.70 + body * Vec3::NEG_Z * 0.21) * s;
            let fits = |r: &Entity| {
                let (c, long) = (r.rope.as_deref()?, hand.distance(r.pos));
                if !c.desc.climb || c.desc.end.is_some() || !(0.4 * s..c.len).contains(&long) {
                    return None;
                }
                let far = c.nearest(hand).0;
                // Ein eben geworfenes hängt noch gerade unter seinem Haken
                let how = match c.on.iter().any(|l| l.who == e.id) {
                    true => (0, 0.0),
                    _ if far < 1.1 * s => (1, far),
                    _ if throws && c.is_new() => (2, -(r.id as f32)),
                    _ => return None,
                };
                Some((how, r.id, long))
            };
            let all = self.entities.of(CLIMB).filter_map(fits);
            let (_, rope, long) = all.min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal))?;
            let foot = (!throws).then(|| hand - up * 1.36 * s);
            Some((rope, Load { who: e.id, s: long, hand, foot, throw: None }))
        };
        self.entities.of(CHAR).filter_map(one).collect()
    }
}

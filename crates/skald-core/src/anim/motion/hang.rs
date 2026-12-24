//! Ein Bild einer Figur, und wer es rechnet: die Aufnahmen, oder die Schlüssel. An Wänden, Seilen und im Wasser sind es
//! immer die Schlüssel, denn nur sie kennen Halt für Hände und Füße und einen Leib, der nicht aufrecht steht.
use super::{
    super::{
        animator::{Animator, Input},
        settle::{CHEST, FOOT, HAND, HIPS, SPINE, WRIST},
        tread::Probe,
    },
    Motion,
};
use glam::{Quat, Vec3};
use skald_asset::motion::Spot;

/// So viele Sekunden braucht der Körper, bis er nach dem Klettern wieder in seiner Aufnahme steht
const BACK: f32 = 0.35;

impl Animator {
    /// Pose berechnen. `ground(x, z)` liefert Höhe und Normale des Bodens, `probe` auch feste Körper darauf.
    pub fn solve(&mut self, i: &Input, dt: f32, ground: &dyn Fn(f32, f32) -> (f32, Vec3), probe: Option<Probe>) {
        self.falls.clear();
        self.past.clone_from(&self.global);
        // Im Sattel führt das Tier den Leib, nicht die Aufnahme
        let Some(mut m) = self.motion.take_if(|_| self.saddle.is_none()) else {
            return self.solve_keyed(i, dt, ground, probe);
        };
        if self.rig.human() && i.hold.is_some_and(|h| !h.walks) {
            self.hold_on(i, dt, &mut m);
            self.motion = Some(m);
            return self.solve_keyed(i, dt, ground, probe);
        }
        let back = std::mem::take(&mut m.hung);
        self.motion = Some(m);
        if back {
            self.stand_up(i);
        }
        self.solve_bones(i, dt, ground, probe);
    }
    /// Die Aufnahmen laufen weiter, aber niemand sieht sie. Im ersten Bild geht der Körper von dort aus, wo sie ihn ließen
    fn hold_on(&mut self, i: &Input, dt: f32, m: &mut Motion) {
        let u = self.rig.unit() * i.scale;
        self.impel(m, i, u, dt);
        m.drift = Spot::default();
        self.return_to_self();
        let begins = !std::mem::replace(&mut m.hung, true);
        if m.take_cut().is_none() && !begins {
            return;
        }
        if begins {
            self.meet(i);
        }
        self.settle.ask();
    }
    /// Was zuletzt zu sehen war, gilt auch den Schlüsseln als ihr letztes Bild
    fn meet(&mut self, i: &Input) {
        let [hi, si, ci, ..] = self.rig.spine;
        let g = &self.global;
        self.settle.last(HIPS, g[hi]);
        self.settle.last(SPINE, (g[si].0, Vec3::ZERO));
        self.settle.last(CHEST, (g[ci].0, Vec3::ZERO));
        for k in 0..2 {
            let (hand, foot) = (g[self.rig.arm[k].c], g[self.rig.leg[k].c]);
            self.settle.last(HAND + k, (Quat::IDENTITY, hand.1));
            self.settle.last(WRIST + k, (hand.0, Vec3::ZERO));
            self.settle.last(FOOT + k, foot);
        }
        self.bent = [None; 4];
        let body = i.hold.map_or(Quat::from_rotation_y(i.yaw.to_radians()), |h| h.body);
        self.last_pos = i.pos + body * (Vec3::Y * self.rig.bind[hi].y * i.scale);
    }
    /// Wieder auf eigenen Füßen: Die Aufnahme setzt bei der Haltung an, in der die Schlüssel ihn ließen
    fn stand_up(&mut self, i: &Input) {
        self.layers.retain(|l| !l.out);
        if self.fresh {
            return;
        }
        let bones = self.global.clone();
        self.adopt(&bones, i);
        self.motion().cut(BACK);
    }
    /// Löst eine neue Bewegung die alte sofort ab, statt sie zu überblenden?
    pub(in super::super) fn whole(&self) -> bool {
        self.motion.as_ref().is_some_and(|m| !m.hung)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::{Clip, Grip, Hold, Rig};
    use skald_asset::{Bone, motion::Skeleton};
    use std::sync::Arc;

    const DT: f32 = 1.0 / 60.0;
    const HIGH: f32 = 0.96;

    /// Eine Figur, die aus einer Aufnahme steht
    fn figure() -> Animator {
        let s = Skeleton::human();
        let bone =
            |i: usize| Bone { name: s.names[i].clone(), parent: s.parent[i], pos: s.offset[i], rot: Quat::IDENTITY };
        let bones: Vec<_> = (0..s.len()).map(bone).collect();
        let mut a = Animator::new(Arc::new(Rig::new(&bones).unwrap()), Arc::new(Clip::empty()));
        let take = Arc::new(Clip::empty()).baked().unwrap();
        let stands = Clip { keys: vec![], bones: Some(take), ..Clip::empty() };
        assert!(a.rest_on(&stands, 0.0));
        a
    }
    #[test]
    fn a_recorded_figure_swims_flat_and_stands_up_again() {
        let mut a = figure();
        let step = Grip { at: Vec3::new(0.1, 0.75, 0.5), w: 1.0, ..Grip::default() };
        let free = Grip::default();
        let mut last = None;
        for k in 0..240 {
            let holds = (60..150).contains(&k);
            // Bäuchlings, die Hüfte bleibt, wo sie war
            let body = if holds { Quat::from_rotation_x(-80f32.to_radians()) } else { Quat::IDENTITY };
            let hold = holds.then_some(Hold {
                hand: [free; 2],
                foot: [free, step],
                body,
                point: 0.0,
                floor: -9.0,
                rock: [None; 4],
                walks: false,
            });
            let pos = Vec3::Y * HIGH - body * (Vec3::Y * HIGH);
            let i = Input { pos, scale: 1.0, airborne: holds, hold, ..Input::default() };
            a.advance(DT);
            a.solve(&i, DT, &|_, _| (if holds { -9.0 } else { 0.0 }, Vec3::Y), None);
            let (hips, head) = (a.global[a.rig.spine[0]].1, a.head_pos().unwrap());
            if k == 59 || k == 239 {
                assert!(head.y - hips.y > 0.45, "{k}: upright, {}", head - hips);
            }
            if k == 149 {
                assert!((head.y - hips.y).abs() < 0.3 && hips.z - head.z > 0.4, "flat, {}", head - hips);
                let ankle = a.global[a.rig.leg[1].c].1;
                assert!(ankle.distance(step.joint(false, a.rig.ankle, 1.0)) < 0.03, "the foot is on its hold, {ankle}");
            }
            if let Some((h, f)) = last.replace((head, hips)) {
                assert!(head.distance(h) < 0.17 && hips.distance(f) < 0.1, "{k}: {} {}", head - h, hips - f);
            }
        }
    }
}

use super::{Travel, ctx::Ctx, limb::FOOT};
use crate::anim::Animator;
use glam::Vec3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub deep: f32,
    pub part: &'static str,
    pub slip: f32,
    pub miss: f32,
    pub limb: &'static str,
}
const BODY: [(&str, f32); 9] = [
    ("head", 0.09),
    ("chest", 0.11),
    ("hips", 0.11),
    ("fore_l", 0.04),
    ("fore_r", 0.04),
    ("shin_l", 0.05),
    ("shin_r", 0.05),
    ("foot_l", 0.03),
    ("foot_r", 0.03),
];

impl Travel {
    pub(super) fn measure(&mut self, a: &Animator, last: &mut [Option<Vec3>; 4], cx: &Ctx) -> Report {
        let s = cx.s;
        let mut r = Report::default();
        let Some(hips) = a.bone_pos("hips") else { return r };
        let eyes = [(0.45, 0.15), (0.40, 1.10), (0.55, -0.55)].map(|(o, y)| hips + (self.out * o + Vec3::Y * y) * s);
        let eyes: Vec<Vec3> = eyes.into_iter().filter(|e| cx.feel.free(*e, 0.02)).collect();
        {
            for (k, (n, thick)) in BODY.into_iter().enumerate() {
                let Some(p) = a.bone_pos(n) else { continue };
                let mut deep = cx.feel.nearest(p, thick * s).map_or(0.0, |(d, _, _)| thick * s - d);
                let hidden = |eye: &Vec3| {
                    let d = p - *eye;
                    cx.feel.ray(*eye, d, d.length()).map_or(0.0, |h| (h.pos - p).dot(h.normal).max(0.0))
                };
                let from = eyes.iter().chain(&self.seen[k]);
                let behind = from.map(hidden).fold(f32::MAX, f32::min);
                if behind <= 0.0 || self.seen[k].is_none() {
                    self.seen[k] = Some(p);
                }
                if behind > 0.0 && behind < f32::MAX {
                    deep = deep.max(behind + thick * s);
                }
                self.free[k] |= (deep < 0.01 && self.held > 0.15) || self.held > 0.3;
                if std::env::var_os("SKALD_SQ").is_some() && self.mode.name() == "squeeze" && deep > 0.0 {
                    let near = cx.feel.nearest(p, 0.4);
                    eprintln!("SQ part {n} deep {deep:.3} behind {behind:.3} free {} at {p:?} near {near:?}", self.free[k]);
                }
                if deep > r.deep && self.free[k] {
                    (r.deep, r.part) = (deep, n);
                }
            }
        }
        for (k, l) in self.limbs.0.iter().enumerate() {
            let name = ["hand_l", "hand_r", "foot_l", "foot_r"][k];
            let Some(p) = a.bone_pos(name).filter(|_| l.holds()) else {
                last[k] = None;
                continue;
            };
            let off = p - l.grip.at;
            if let Some(old) = last[k].replace(off) {
                let d = off.distance(old);
                if d > r.slip.max(r.miss) {
                    r.limb = name;
                }
                r.slip = r.slip.max(d);
            }
            let long = if k < FOOT { 0.092 } else { 0.17 } * s;
            let far = off.length() - long;
            if far > r.slip.max(r.miss) {
                r.limb = name;
            }
            r.miss = r.miss.max(far);
        }
        r
    }
}

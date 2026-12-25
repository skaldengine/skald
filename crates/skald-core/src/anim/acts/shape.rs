use super::super::{
    clip::Clip,
    motion::{BoneClip, matching::body, wrap_rad},
};
use super::Stance;
use glam::Vec3;
use skald_asset::motion::{BonePose, Human as H, Spot};
use std::sync::Arc;

const JOLT: f32 = 0.6;
const LATE: f32 = 0.2;
const STEP: f32 = 0.05;

#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub way: Spot,
    pub push: Vec3,
    pub head: Vec3,
    pub twist: f32,
    pub rise: f32,
    pub top: f32,
    pub doors: Vec<(f32, Stance)>,
}
struct Sight {
    chest: Vec3,
    head: Vec3,
    turn: f32,
    high: f32,
}
fn see(b: &BoneClip, way: Spot, t: f32) -> Sight {
    let (mut p, mut all) = (BonePose::default(), vec![]);
    b.sample(t, &mut p);
    b.skel.places(&p, &mut all);
    let at = |i: usize| way.pos + way.turn() * all[i].1;
    let ahead = way.turn() * (all[H::CHEST].0 * Vec3::NEG_Z);
    Sight { chest: at(H::CHEST), head: at(H::HEAD) - at(H::HIPS), turn: (-ahead.x).atan2(-ahead.z), high: p.root.y }
}

impl Clip {
    pub fn shape(self: &Arc<Self>, human: bool) -> Arc<Shape> {
        self.shape.get_or_init(|| Arc::new(self.look_at(human))).clone()
    }
    fn look_at(self: &Arc<Self>, human: bool) -> Shape {
        let mut s = Shape { way: self.travel(0.0, self.len), ..Shape::default() };
        let Some(mut b) = human.then(|| self.baked().ok()).flatten().filter(|b| b.skel.len() == H::COUNT) else {
            return s;
        };
        b.base = None;
        let at = |t: f32| see(&b, self.travel(0.0, t), t);
        let first = at(0.0);
        let n = (JOLT.min(self.len) / STEP) as usize;
        for x in (1..=n).map(|k| at(k as f32 * STEP)) {
            let push = x.chest - first.chest;
            if push.length() > s.push.length() {
                (s.push, s.head, s.twist) = (push, x.head - first.head, wrap_rad(x.turn - first.turn));
            }
        }
        s.rise = at(self.len).high - first.high;
        s.top = (0..=32).map(|k| at(self.len * k as f32 / 32.0).high - first.high).fold(s.rise, f32::max);
        let last = self.events.first().map_or(self.len * 0.3, |e| e.t.min(self.len * 0.3)).min(LATE);
        let last = if self.keys.is_empty() { last.max(0.0) } else { 0.0 };
        let dt = (1.0 / 30.0f32).min(self.len);
        let mut all = vec![];
        for t in (0..).map(|k| k as f32 * STEP).take_while(|t| *t <= last) {
            let (mut p, mut q) = (BonePose::default(), BonePose::default());
            b.sample(t, &mut p);
            b.sample(t + dt, &mut q);
            let legs = body(&b.skel, &p, &q, self.travel(t, t + dt), dt);
            b.skel.places(&p, &mut all);
            s.doors.push((t, Stance { legs, hands: H::HAND.map(|k| all[k].1) }));
        }
        s
    }
}

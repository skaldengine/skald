use super::{Hands, Human, Skeleton, Things};
use glam::{Quat, Vec3};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BonePose {
    pub root: Vec3,
    pub rot: Vec<Quat>,
    pub slide: Vec<Vec3>,
    pub hands: Hands,
    pub things: Things,
}

pub(super) fn nlerp(a: Quat, b: Quat, t: f32) -> Quat {
    let s = if a.dot(b) < 0.0 { -t } else { t };
    Quat::from_xyzw(
        a.x * (1.0 - t) + b.x * s,
        a.y * (1.0 - t) + b.y * s,
        a.z * (1.0 - t) + b.z * s,
        a.w * (1.0 - t) + b.w * s,
    )
    .normalize()
}

impl BonePose {
    pub fn rest(s: &Skeleton) -> Self {
        Self {
            root: s.offset.first().copied().unwrap_or_default(),
            rot: vec![Quat::IDENTITY; s.len()],
            ..Self::default()
        }
    }
    pub fn copy(&mut self, o: &Self) {
        self.root = o.root;
        self.rot.clear();
        self.rot.extend_from_slice(&o.rot);
        self.slide.clear();
        self.slide.extend_from_slice(&o.slide);
        self.hands.copy(&o.hands);
        self.things = o.things;
    }
    pub fn blend(&mut self, b: &Self, w: f32, mask: Option<&[f32]>) {
        let of = |i: usize| w * mask.map_or(1.0, |m| m[i]);
        self.root = self.root.lerp(b.root, of(0));
        for (i, (q, p)) in self.rot.iter_mut().zip(&b.rot).enumerate() {
            let w = of(i);
            if w >= 1.0 {
                *q = *p;
            } else if w > 0.0 {
                *q = nlerp(*q, *p, w);
            }
        }
        self.slide_with(&b.slide, |i, s, o| s.lerp(o, of(i)));
        self.hands.blend(&b.hands, mask.map_or([w; 2], |_| Human::FINGERS.map(of)));
        self.things.blend(&b.things, mask.map_or([w; 2], |_| [Human::HAND[1], Human::CHEST].map(of)));
    }
    pub fn add(&mut self, d: &Self, w: f32, mask: Option<&[f32]>) {
        let of = |i: usize| w * mask.map_or(1.0, |m| m[i]);
        self.root += d.root * of(0);
        for (i, (q, p)) in self.rot.iter_mut().zip(&d.rot).enumerate() {
            let w = of(i);
            if w > 0.0 {
                *q = (*q * nlerp(Quat::IDENTITY, *p, w)).normalize();
            }
        }
        self.slide_with(&d.slide, |i, s, o| s + o * of(i));
    }
    fn slide_with(&mut self, o: &[Vec3], f: impl Fn(usize, Vec3, Vec3) -> Vec3) {
        if self.slide.is_empty() && o.is_empty() {
            return;
        }
        self.slide.resize(self.rot.len(), Vec3::ZERO);
        for (i, s) in self.slide.iter_mut().enumerate() {
            *s = f(i, *s, o.get(i).copied().unwrap_or_default());
        }
    }
    pub fn minus(&self, base: &Self) -> Self {
        let rot = self.rot.iter().zip(&base.rot).map(|(q, b)| b.inverse() * *q).collect();
        let mut out = Self { root: self.root - base.root, rot, slide: self.slide.clone(), ..Self::default() };
        out.slide_with(&base.slide, |_, s, o| s - o);
        out
    }
    pub fn mirrored(&self, other: &[usize]) -> Self {
        let flip = |q: Quat| Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        let side = Vec3::new(-1.0, 1.0, 1.0);
        Self {
            root: self.root * side,
            slide: other.iter().filter_map(|o| self.slide.get(*o)).map(|s| *s * side).collect(),
            rot: other.iter().map(|o| flip(self.rot[*o])).collect(),
            hands: self.hands.mirrored(),
            things: Things::default(),
        }
    }
}

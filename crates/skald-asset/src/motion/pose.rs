//! Eine Haltung aus Knochen: Ort der Hüfte und Drehung jedes Knochens zu seinem Elternknochen.
use super::{Hands, Human, Skeleton, Things};
use glam::{Quat, Vec3};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BonePose {
    /// Hüfte, von der Stelle am Boden aus, an der die Figur steht. Vorne ist −z.
    pub root: Vec3,
    /// Je Knochen die Drehung zum Elternknochen, in Ruhe keine
    pub rot: Vec<Quat>,
    /// Einzelne Finger, wenn die Aufnahme sie kennt
    pub hands: Hands,
    /// Waffe und Scheide, wenn die Aufnahme sie führt
    pub things: Things,
}

/// Mischen auf dem kurzen Weg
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
    /// Übernehmen, ohne Speicher anzufordern
    pub fn copy(&mut self, o: &Self) {
        self.root = o.root;
        self.rot.clear();
        self.rot.extend_from_slice(&o.rot);
        self.hands.copy(&o.hands);
        self.things = o.things;
    }
    /// Zu `b` hin mischen. `mask`: Anteil je Knochen, die Hüfte folgt dem der Wurzel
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
        self.hands.blend(&b.hands, mask.map_or([w; 2], |_| Human::FINGERS.map(of)));
        self.things.blend(&b.things, mask.map_or([w; 2], |_| [Human::HAND[1], Human::CHEST].map(of)));
    }
    /// Eine Abweichung daraufsetzen, wie sie `minus` liefert
    pub fn add(&mut self, d: &Self, w: f32, mask: Option<&[f32]>) {
        let of = |i: usize| w * mask.map_or(1.0, |m| m[i]);
        self.root += d.root * of(0);
        for (i, (q, p)) in self.rot.iter_mut().zip(&d.rot).enumerate() {
            let w = of(i);
            if w > 0.0 {
                *q = (*q * nlerp(Quat::IDENTITY, *p, w)).normalize();
            }
        }
    }
    /// Diese Haltung als Abweichung von `base`
    pub fn minus(&self, base: &Self) -> Self {
        let rot = self.rot.iter().zip(&base.rot).map(|(q, b)| b.inverse() * *q).collect();
        Self { root: self.root - base.root, rot, ..Self::default() }
    }
    /// Links und rechts vertauscht. `other` kommt aus [`Skeleton::mirror`]
    pub fn mirrored(&self, other: &[usize]) -> Self {
        let flip = |q: Quat| Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
        Self {
            root: self.root * Vec3::new(-1.0, 1.0, 1.0),
            rot: other.iter().map(|o| flip(self.rot[*o])).collect(),
            hands: self.hands.mirrored(),
            // Die Waffe wechselt nicht die Hand
            things: Things::default(),
        }
    }
}

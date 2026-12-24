//! Körperteile, auf die eine Ebene wirkt.
use anyhow::{Result, bail};
use glam::Quat;
use skald_asset::motion::{BonePose, Human as H};

/// Anteil je Knochen
#[derive(Clone, Debug, PartialEq)]
pub struct Mask(pub [f32; H::COUNT]);

impl Mask {
    pub const NAMES: [&str; 7] = ["full", "upper", "lower", "arms", "arm_l", "arm_r", "head"];
    pub fn full() -> Self {
        Self([1.0; H::COUNT])
    }
    /// Oberkörper: der Rücken gleicht zwischen den Beinen darunter und der Brust darüber aus
    pub fn upper() -> Self {
        let mut m = Self([0.0; H::COUNT]);
        m.0[H::SPINE] = 0.5;
        (H::CHEST..=H::HEAD).for_each(|i| m.0[i] = 1.0);
        m.arm(0).arm(1)
    }
    fn arm(mut self, k: usize) -> Self {
        [H::CLAV[k], H::ARM[k], H::FORE[k], H::HAND[k], H::FINGERS[k]].iter().for_each(|i| self.0[*i] = 1.0);
        self
    }
    pub fn named(n: &str) -> Result<Self> {
        let none = Self([0.0; H::COUNT]);
        Ok(match n {
            "full" => Self::full(),
            "upper" => Self::upper(),
            "lower" => Self(Self::upper().0.map(|w| 1.0 - w)),
            "arms" => none.arm(0).arm(1),
            "arm_l" => none.arm(0),
            "arm_r" => none.arm(1),
            "head" => {
                let mut m = none;
                (m.0[H::NECK], m.0[H::HEAD]) = (0.6, 1.0);
                m
            }
            _ => bail!("unknown mask '{n}'. Allowed: {}", Self::NAMES.join(", ")),
        })
    }
    pub fn is_full(&self) -> bool {
        self.0.iter().all(|w| *w >= 1.0)
    }
    /// Bestimmt diese Ebene die Beine?
    pub fn legs(&self) -> bool {
        self.0[H::FOOT[0]] > 0.5
    }
    /// Mischen nach Richtung im Raum statt zum Elternknochen: Ein Oberkörper, der zielt oder zuschlägt, behält seine
    /// Richtung, auch wenn die Hüfte darunter schwingt. Einzelne Arme und der Kopf hängen dagegen am Körper darunter.
    pub fn lay(&self, a: &mut BonePose, b: &BonePose, w: f32, parent: &[i32]) {
        if self.is_full() || self.legs() || self.0[H::CHEST] == 0.0 || parent.len() != H::COUNT {
            let m = if parent.len() == H::COUNT { Some(&self.0[..]) } else { None };
            a.blend(b, w, m);
            return;
        }
        a.hands.blend(&b.hands, H::FINGERS.map(|i| self.0[i] * w));
        a.things.blend(&b.things, [H::HAND[1], H::CHEST].map(|i| self.0[i] * w));
        let mut ga = [Quat::IDENTITY; H::COUNT];
        let mut gb = ga;
        let mut now = ga;
        for i in 0..H::COUNT {
            let up = |g: &[Quat; H::COUNT]| if parent[i] < 0 { Quat::IDENTITY } else { g[parent[i] as usize] };
            (ga[i], gb[i]) = (up(&ga) * a.rot[i], up(&gb) * b.rot[i]);
            let k = self.0[i] * w;
            if k > 0.0 {
                now[i] = ga[i].slerp(gb[i], k);
                a.rot[i] = (up(&now).inverse() * now[i]).normalize();
            } else {
                // Was nicht dazugehört, hängt weiter an seinem Elternknochen
                now[i] = up(&now) * a.rot[i];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::motion::Skeleton;
    #[test]
    fn upper_body_keeps_its_direction() {
        let s = Skeleton::human();
        let (mut a, mut b) = (BonePose::rest(&s), BonePose::rest(&s));
        a.rot[H::HIPS] = Quat::from_rotation_y(0.7);
        b.rot[H::ARM[1]] = Quat::from_rotation_x(1.2);
        let legs = a.rot[H::LEG[0]];
        Mask::upper().lay(&mut a, &b, 1.0, &s.parent);
        let (mut p, mut q) = (vec![], vec![]);
        s.places(&a, &mut p);
        s.places(&b, &mut q);
        assert!(p[H::HAND[1]].0.angle_between(q[H::HAND[1]].0) < 1e-3);
        assert_eq!(a.rot[H::LEG[0]], legs);
        assert!(Mask::named("tail").unwrap_err().to_string().contains("arm_l"));
    }
}

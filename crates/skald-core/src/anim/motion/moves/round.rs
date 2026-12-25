use crate::anim::motion::BoneClip;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    left: f32,
    half: f32,
    len: f32,
}
impl Round {
    pub fn of(c: &BoneClip) -> Self {
        let n = c.take.frames - 1;
        let k = |k: usize| if c.mirror.is_some() { 1 - k } else { k };
        let hit = |f: usize| (0..n).find(|i| c.take.down(*i, f) && !c.take.down((i + n - 1) % n, f));
        let (left, right) = match (hit(k(0)), hit(k(1))) {
            (Some(a), Some(b)) if a != b => (a as f32 / n as f32, b as f32 / n as f32),
            _ => (0.0, 0.5),
        };
        Self { left, half: (right - left).rem_euclid(1.0), len: c.len() }
    }
    pub fn time(&self, phase: f32) -> f32 {
        let (l, half, p) = (self.left, self.half, phase.rem_euclid(1.0));
        let x = if p < 0.5 { l + p * 2.0 * half } else { l + half + (p - 0.5) * 2.0 * (1.0 - half) };
        x * self.len
    }
    pub fn phase(&self, t: f32) -> f32 {
        let x = (t / self.len.max(1e-3) - self.left).rem_euclid(1.0);
        if x < self.half { 0.5 * x / self.half } else { 0.5 + 0.5 * (x - self.half) / (1.0 - self.half) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phase_and_time_are_inverse() {
        let r = Round { left: 0.7, half: 0.35, len: 1.2 };
        for p in [0.0, 0.2, 0.5, 0.77, 0.99] {
            assert!((r.phase(r.time(p)) - p).abs() < 1e-4, "{p}");
        }
        assert!((r.time(0.5) - (0.7 + 0.35) * 1.2).abs() < 1e-5);
    }
}

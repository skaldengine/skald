//! Dinge, deren Lage eine Aufnahme mitbringt: die Waffe, die in der Hand rollt, und die Scheide, die sie verlässt.
use super::pose::nlerp;
use glam::{Quat, Vec3};

/// Waffe in der rechten Hand, Scheide
pub const THINGS: [&str; 2] = ["weapon", "sheath"];

/// Ort und Drehung der Waffe von der rechten Hand aus, der Scheide von der Brust aus, in deren Achsen
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Things {
    /// Wie sehr sie aus einer Aufnahme kommen, 0..1
    pub known: [f32; 2],
    pub at: [(Vec3, Quat); 2],
}
impl Things {
    pub fn new(at: [Option<(Vec3, Quat)>; 2]) -> Self {
        Self { known: at.map(|a| if a.is_some() { 1.0 } else { 0.0 }), at: at.map(Option::unwrap_or_default) }
    }
    pub fn blend(&mut self, b: &Self, w: [f32; 2]) {
        for k in 0..2 {
            let (old, new) = (self.known[k] * (1.0 - w[k]), b.known[k] * w[k]);
            self.known[k] = old + new;
            if new > 0.0 {
                let ((p, q), (r, s), u) = (self.at[k], b.at[k], new / (old + new));
                self.at[k] = if u >= 1.0 { (r, s) } else { (p.lerp(r, u), nlerp(q, s, u)) };
            }
        }
    }
    pub(super) fn save(&self) -> [f32; 14] {
        let mut out = [0.0; 14];
        for (o, (p, q)) in out.chunks_exact_mut(7).zip(self.at) {
            o[..3].copy_from_slice(&p.to_array());
            o[3..].copy_from_slice(&q.to_array());
        }
        out
    }
    pub(super) fn load(v: &[f32; 14], known: [bool; 2]) -> Self {
        let at = [0, 7].map(|i| (Vec3::from_slice(&v[i..]), Quat::from_slice(&v[i + 3..])));
        Self { known: known.map(|k| if k { 1.0 } else { 0.0 }), at }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_thing_comes_from_whoever_knows_it() {
        let a = Things::new([Some((Vec3::X, Quat::from_rotation_x(1.0))), None]);
        assert_eq!(Things::load(&a.save(), [true, false]), a);
        let mut b = Things::default();
        b.blend(&a, [0.5; 2]);
        assert_eq!((b.known, b.at[0]), ([0.5, 0.0], a.at[0]));
        b.blend(&Things::default(), [1.0; 2]);
        assert_eq!(b.known, [0.0; 2]);
    }
}

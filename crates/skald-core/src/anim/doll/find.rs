//! Welches Teil des Körpers getroffen wurde und was mit ihm nachgibt.
use super::{DollPlan, Form, Part};
use glam::{Quat, Vec3};

impl DollPlan {
    /// Das Teil, das einem Punkt am nächsten ist. `at` sind die Lagen der Knochen in der Welt
    pub fn nearest(&self, p: Vec3, scale: f32, at: &[(Quat, Vec3)]) -> usize {
        let far = |part: &Part| {
            let (q, o) = at[part.bone];
            let l = q.inverse() * (p - o) / scale;
            match part.form {
                Form::Capsule { a, b, r } => {
                    let t = ((l - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
                    l.distance(a + (b - a) * t) - r
                }
                Form::Box { mid, half } => ((l - mid).abs() - half).max(Vec3::ZERO).length(),
            }
        };
        let d: Vec<f32> = self.parts.iter().map(far).collect();
        (0..d.len()).min_by(|a, b| d[*a].total_cmp(&d[*b])).unwrap_or(0)
    }
    /// Alles, was bei einem Treffer an Teil `k` nachgibt: das ganze Glied, am Rumpf alles darüber
    pub fn limb(&self, k: usize) -> Vec<bool> {
        let mut top = k;
        while let Some(p) = self.parts[top].parent.filter(|p| !self.parts[*p].trunk && !self.parts[top].trunk) {
            top = p;
        }
        self.below(top)
    }
    /// Das Teil `k` und alles, was daran hängt
    pub fn below(&self, k: usize) -> Vec<bool> {
        let mut out = vec![false; self.parts.len()];
        out[k] = true;
        for i in k + 1..self.parts.len() {
            out[i] = self.parts[i].parent.is_some_and(|p| out[p]);
        }
        out
    }
}

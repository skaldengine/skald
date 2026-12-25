use glam::{Quat, Vec3};

const POINTS: usize = 40;

#[derive(Debug)]
pub struct Shape {
    at: Vec<Vec3>,
    step: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub dir: Vec3,
    pub near: Vec3,
    pub dist: f32,
    pub spread: f32,
    pub loud: f32,
}
impl Shape {
    pub fn path(p: &[Vec3]) -> Self {
        let whole: f32 = p.windows(2).map(|w| w[0].distance(w[1])).sum();
        let n = ((whole / 1.5).ceil() as usize).clamp(2, POINTS);
        let step = whole / (n - 1) as f32;
        let mut at = Vec::with_capacity(n);
        let (mut i, mut gone) = (0, 0.0);
        for k in 0..n {
            let want = step * k as f32;
            while i + 2 < p.len() && gone + p[i].distance(p[i + 1]) < want {
                gone += p[i].distance(p[i + 1]);
                i += 1;
            }
            let l = p[i].distance(p[i + 1]).max(1e-4);
            at.push(p[i].lerp(p[i + 1], ((want - gone) / l).clamp(0.0, 1.0)));
        }
        Self { at, step }
    }
    pub fn cube(mid: Vec3, size: Vec3, yaw: f32) -> Self {
        let q = Quat::from_rotation_y(yaw.to_radians());
        let mut axes = [(size.x, Vec3::X), (size.y, Vec3::Y), (size.z, Vec3::Z)];
        axes.sort_by(|a, b| b.0.total_cmp(&a.0));
        let long = axes[0].0.max(0.1);
        let count = axes.map(|a| ((a.0 / long * 6.0).round() as usize).clamp(1, 6));
        let count = [count[0], count[1].min(3), count[2].min(2)];
        let f = |k: usize, n: usize| if n == 1 { 0.0 } else { k as f32 / (n - 1) as f32 - 0.5 };
        let mut at = vec![];
        for a in 0..count[0] {
            for b in 0..count[1] {
                for c in 0..count[2] {
                    let p = axes[0].1 * axes[0].0 * f(a, count[0])
                        + axes[1].1 * axes[1].0 * f(b, count[1])
                        + axes[2].1 * axes[2].0 * f(c, count[2]);
                    at.push(mid + q * p);
                }
            }
        }
        Self { at, step: long / count[0] as f32 }
    }
    pub fn ball(&self) -> (Vec3, f32) {
        let mid = self.at.iter().sum::<Vec3>() / self.at.len() as f32;
        (mid, self.at.iter().map(|p| p.distance(mid)).fold(0.0, f32::max))
    }
    pub fn view(&self, ear: Vec3, size: f32, half: i8) -> View {
        let d2 = |p: &Vec3| p.distance_squared(ear);
        let k = (0..self.at.len()).min_by(|a, b| d2(&self.at[*a]).total_cmp(&d2(&self.at[*b]))).unwrap_or(0);
        let near = self.nearest(ear, k);
        let (mut sum, mut all, mut here) = (Vec3::ZERO, 0.0, 0.0);
        let mid = self.at[self.at.len() / 2];
        for (i, p) in self.at.iter().enumerate() {
            let w = 1.0 / (d2(p) + size * size);
            here += 1.0 / (p.distance_squared(mid) + size * size);
            let share = match (half, i.cmp(&k)) {
                (0, _) => 1.0,
                (_, std::cmp::Ordering::Equal) => 0.5,
                (-1, o) => o.is_lt() as u8 as f32,
                (_, o) => o.is_gt() as u8 as f32,
            };
            sum += (*p - ear) / (d2(p) + 0.04).sqrt() * w * share;
            all += w * share;
        }
        let dist = near.distance(ear);
        let mean = sum / all.max(1e-9);
        View {
            dir: mean.normalize_or((near - ear).normalize_or(Vec3::Y)),
            near,
            dist,
            spread: (1.0 - mean.length()).clamp(0.0, 1.0),
            loud: (all / here).sqrt().min(1.0),
        }
    }
    fn nearest(&self, ear: Vec3, k: usize) -> Vec3 {
        let on = |a: Vec3, b: Vec3| {
            let d = b - a;
            a + d * ((ear - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)
        };
        let mut best = self.at[k];
        for o in [k.wrapping_sub(1), k + 1].into_iter().filter_map(|o| self.at.get(o)) {
            let p = on(self.at[k], *o);
            if o.distance(self.at[k]) < self.step * 1.6 && p.distance(ear) < best.distance(ear) {
                best = p;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_river_is_wide_close_by_and_falls_off_slowly() {
        let s = Shape::path(&[Vec3::new(-60.0, 0.0, 0.0), Vec3::new(60.0, 0.0, 0.0)]);
        let v = |z: f32| s.view(Vec3::new(3.0, 0.0, z), 1.5, 0);
        assert!((v(5.0).dist - 5.0).abs() < 0.05);
        assert!(v(1.0).spread > v(20.0).spread && v(20.0).spread > v(200.0).spread);
        let drop = |a: f32| 20.0 * (v(a).loud / v(a * 2.0).loud).log10();
        assert!((2.0..4.2).contains(&drop(6.0)), "{}", drop(6.0));
        assert!((5.0..6.5).contains(&drop(200.0)), "{}", drop(200.0));
        let ear = Vec3::new(0.0, 0.0, 4.0);
        assert!(s.view(ear, 1.5, -1).dir.x < -0.2 && s.view(ear, 1.5, 1).dir.x > 0.2);
    }
    #[test]
    fn a_box_surrounds_who_stands_inside() {
        let s = Shape::cube(Vec3::ZERO, Vec3::new(10.0, 6.0, 4.0), 30.0);
        assert!(s.view(Vec3::ZERO, 1.0, 0).spread > 0.7);
        assert!(s.view(Vec3::new(40.0, 0.0, 0.0), 1.0, 0).spread < 0.05);
    }
}

use super::Rays;
use glam::{Mat4, Vec3};
use skald_gpu::TlasInstance;

const FLAT: f32 = 1e-4;
const SAME: f32 = 2e-4;
const STEP: f32 = 5e-4;
const NEAR: f32 = 64.0;
const NOISE: f32 = 2e-7;
const BACK: usize = 128;

#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    pub who: u32,
    pub veil: bool,
    at: [usize; 2],
    n: Vec3,
    d: f32,
    mid: Vec3,
    radius: f32,
}
impl Sheet {
    pub fn of(who: u32, veil: bool, (min, max): (Vec3, Vec3), x: &Mat4) -> Option<Self> {
        let axes = [x.x_axis, x.y_axis, x.z_axis].map(|a| a.truncate());
        let size = max - min;
        let thick = |k: usize| size[k] * axes[k].length();
        let k = (0..3).min_by(|a, b| thick(*a).total_cmp(&thick(*b)))?;
        let (a, b) = (axes[(k + 1) % 3] * size[(k + 1) % 3], axes[(k + 2) % 3] * size[(k + 2) % 3]);
        let n = a.cross(b).try_normalize().filter(|_| thick(k) <= FLAT)?;
        let first = n.to_array().into_iter().find(|c| c.abs() > 0.1)?;
        let (n, mid) = (n * first.signum(), x.transform_point3((min + max) * 0.5));
        Some(Self { who, veil, at: [0; 2], n, d: n.dot(mid), mid, radius: (a.length() + b.length()) * 0.5 })
    }
    pub fn moved(self, by: [usize; 2]) -> Self {
        Self { at: [self.at[0] + by[0], self.at[1] + by[1]], ..self }
    }
    fn noise(&self) -> f32 {
        self.mid.length() * NOISE
    }
    fn step(&self, eye: Vec3) -> f32 {
        let far = (self.mid.distance(eye) + self.radius) / NEAR;
        STEP * far.max(1.0).log2().ceil().exp2() + 2.0 * self.noise()
    }
    fn covers(&self, o: &Self) -> bool {
        self.n.dot(o.n) > 1.0 - 1e-6 && self.mid.distance_squared(o.mid) < (self.radius + o.radius).powi(2)
    }
}

fn shifts(all: &[Sheet], eye: Vec3) -> Vec<f32> {
    let mut out: Vec<f32> = Vec::with_capacity(all.len());
    for (k, s) in all.iter().enumerate() {
        if !s.veil {
            out.push(0.0);
            continue;
        }
        if k > 0 && all[k - 1].who == s.who {
            out.push(out[k - 1]);
            continue;
        }
        let from = k.saturating_sub(BACK);
        let mut taken: Vec<f32> = (from..k).filter(|j| all[*j].covers(s)).map(|j| out[j]).collect();
        taken.sort_by(f32::total_cmp);
        let (step, mut at) = (s.step(eye), 0.0);
        for t in taken {
            if t - at >= step {
                break;
            }
            at = at.max(t + step);
        }
        out.push(at);
    }
    out
}

pub fn apart(rays: &mut Rays, eye: Vec3) {
    let Rays { all, clear, sheets, .. } = rays;
    if sheets.len() < 2 || !sheets.iter().any(|s| s.veil) {
        return;
    }
    sheets.sort_by(|a, b| a.d.total_cmp(&b.d));
    for one in sheets.chunk_by_mut(|a, b| b.d - a.d <= SAME + a.noise().max(b.noise())) {
        if one.len() < 2 {
            continue;
        }
        one.sort_by_key(|s| (s.veil, s.who));
        for (s, by) in one.iter().zip(shifts(one, eye)).filter(|(_, by)| *by > 0.0) {
            let by = s.n * by.copysign(s.n.dot(eye) - s.d);
            let push = |t: Option<&mut TlasInstance>| {
                if let Some(t) = t {
                    (0..3).for_each(|k| t.xform[k * 4 + 3] += by[k]);
                }
            };
            push(all.get_mut(s.at[0]));
            push(clear.get_mut(s.at[1]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::raster::tests::text;

    const BOX: (Vec3, Vec3) = (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 1.0));

    fn world(places: &[(Mat4, bool)]) -> Rays {
        let mut r = Rays::default();
        for (k, (x, veil)) in places.iter().enumerate() {
            let t = TlasInstance::new(bytemuck::cast(crate::gpu_types::rows(x)), k as u32, 1, 7, false);
            r.sheets.extend(Sheet::of(k as u32, *veil, BOX, x).map(|s| s.moved([k; 2])));
            r.all.push(t);
            r.clear.push(t);
        }
        r
    }
    fn heights(r: &Rays) -> Vec<f32> {
        r.clear.iter().map(|t| t.xform[7]).collect()
    }
    fn seen(r: &Rays, eye: Vec3, d: Vec3) -> usize {
        let hits = |from: f32| {
            let t = heights(r).into_iter().map(|h| (h - eye.y) / d.y);
            t.filter(|t| *t > from).min_by(f32::total_cmp)
        };
        let (mut from, mut n) = (0.0, 0);
        while let Some(t) = hits(from) {
            (from, n) = (t + 1e-4 + t * 2e-6, n + 1);
        }
        n
    }

    #[test]
    fn veils_in_one_plane_are_met_one_after_the_other() {
        let at = |x: f32| (Mat4::from_translation(Vec3::new(x, 0.0, 0.0)), true);
        for far in [0.5, 5.0, 60.0, 400.0] {
            for eye in [Vec3::new(0.2, far, 0.3), Vec3::new(0.2, -far, 0.3)] {
                let down = (Vec3::new(0.1, 0.0, 0.1) - eye).normalize();
                let mut r = world(&[at(0.0), at(0.3), at(-0.2), at(0.1)]);
                assert_eq!(seen(&r, eye, down), 1);
                apart(&mut r, eye);
                assert_eq!(seen(&r, eye, down), 4, "{far} m away");
                let h = heights(&r);
                assert!(
                    h[0] == 0.0 && h.windows(2).all(|w| (w[1] - w[0]) * eye.y > 0.0),
                    "the later one is nearer: {h:?}"
                );
                assert_eq!(heights(&r), r.all.iter().map(|t| t.xform[7]).collect::<Vec<_>>());
            }
        }
        for file in ["glass_find.slang", "glass_path.slang"] {
            let t = text(file).unwrap();
            assert!(t.contains("1e-4") && t.contains("2e-6"), "{file} goes on by another step after a veil");
        }
    }
    #[test]
    fn what_does_not_cover_a_veil_in_its_plane_stays_where_it_is() {
        let at = |x: f32, y: f32| Mat4::from_translation(Vec3::new(x, y, 0.0));
        let eye = Vec3::new(0.0, 3.0, 0.0);
        for places in [
            vec![(at(0.0, 1.0), true)],
            vec![(at(0.0, 1.0), true), (at(9.0, 1.0), true)],
            vec![(at(0.0, 1.0), true), (at(0.0, 1.002), true)],
            vec![(at(0.0, 1.0), false), (at(0.0, 1.0), false)],
            vec![(at(0.0, 0.0), true), (Mat4::from_rotation_x(1.0), true)],
        ] {
            let mut r = world(&places);
            let old = r.clear.clone();
            apart(&mut r, eye);
            assert_eq!(r.clear, old, "{places:?}");
        }
    }
    #[test]
    fn a_pane_never_moves_and_a_veil_on_it_comes_to_the_eye() {
        let x = Mat4::IDENTITY;
        let mut r = world(&[(x, true), (x, false), (x, true)]);
        apart(&mut r, Vec3::Y * 2.0);
        let h = heights(&r);
        assert!(h[1] == 0.0 && h[0] > 0.0 && h[2] > h[0], "{h:?}");
    }
    #[test]
    fn the_parts_of_one_veil_move_together_and_a_small_step_of_the_eye_changes_nothing() {
        let x = Mat4::from_rotation_translation(glam::Quat::from_rotation_z(0.7), Vec3::new(30.0, 4.0, -8.0));
        let turned = x * Mat4::from_rotation_y(2.0);
        let new = || {
            let mut r = world(&[(x, true), (turned, true), (turned, true)]);
            r.sheets[2].who = 1;
            r
        };
        let (mut a, mut b) = (new(), new());
        apart(&mut a, Vec3::ZERO);
        apart(&mut b, Vec3::new(0.02, 0.01, 0.0));
        assert_eq!(a.clear, b.clear);
        let by = |k: usize| [3, 7, 11].map(|c| a.clear[k].xform[c] - new().clear[k].xform[c]);
        assert_eq!(by(0), [0.0; 3]);
        assert!(by(1) == by(2) && by(1) != [0.0; 3]);
    }
    #[test]
    fn only_a_flat_mesh_is_a_sheet() {
        let of = |max: Vec3, x: Mat4| Sheet::of(0, true, (-max, max), &x).is_some();
        assert!(of(Vec3::new(1.0, 0.0, 1.0), Mat4::IDENTITY));
        assert!(!of(Vec3::new(1.0, 0.01, 1.0), Mat4::IDENTITY));
        assert!(!of(Vec3::new(1.0, 0.0, 0.0), Mat4::IDENTITY), "a line");
        assert!(!of(Vec3::new(1.0, 0.0, 1.0), Mat4::from_scale(Vec3::ZERO)));
    }
}

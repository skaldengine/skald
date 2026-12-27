use super::Targets;
use crate::{Camera, View, gpu_types::FrameGpu};
use glam::{Mat4, Vec2, Vec3, Vec4};

pub const NEAR: f32 = 0.05;

pub struct Eye {
    pub pos: Vec3,
    pub view: Mat4,
    pub vp: Mat4,
    pub vp_clean: Mat4,
    pub jitter: Vec2,
    pub frustum: [[f32; 4]; 5],
    pub lod_px: f32,
    pub lod: f32,
    pub res: Vec2,
    pub focal: f32,
}

pub struct Last {
    pub vp: Mat4,
    pub inv: Mat4,
    pub cam: Vec3,
    pub time: f32,
}
impl Default for Last {
    fn default() -> Self {
        Self { vp: Mat4::IDENTITY, inv: Mat4::IDENTITY, cam: Vec3::ZERO, time: f32::NAN }
    }
}
impl Last {
    pub fn still(&self, v: &View) -> bool {
        v.time == self.time
    }
    pub fn passed(&self, v: &View) -> f32 {
        if self.still(v) { 1e-4 } else { v.dt.max(1e-4) }
    }
}

impl Eye {
    pub fn new(c: &Camera, t: &Targets, lod: f32, n: u64, steps: u32) -> Self {
        Self::sized(c, [t.res, t.out], lod, n, steps)
    }
    fn sized(c: &Camera, [res, out]: [[u32; 2]; 2], lod: f32, n: u64, steps: u32) -> Self {
        let (rw, rh) = (res[0] as f32, res[1] as f32);
        let phases = ((out[0] as f32 / rw).powi(2) * 8.0).ceil() as u32;
        let ji = (n as u32 % phases.max(steps)) + 1;
        let jitter = Vec2::new(halton(ji, 2) - 0.5, halton(ji, 3) - 0.5);
        let view = c.view();
        let aspect = out[0] as f32 / out[1] as f32;
        let mut proj = Mat4::perspective_infinite_reverse_rh(c.fov.to_radians(), aspect, NEAR);
        proj.y_axis.y *= -1.0;
        let vp_clean = proj * view;
        let vp = Mat4::from_translation(Vec3::new(jitter.x * 2.0 / rw, jitter.y * 2.0 / rh, 0.0)) * vp_clean;
        let m = vp_clean.transpose();
        let plane = |p: Vec4| (p / p.truncate().length()).to_array();
        let frustum = [
            plane(m.w_axis + m.x_axis),
            plane(m.w_axis - m.x_axis),
            plane(m.w_axis + m.y_axis),
            plane(m.w_axis - m.y_axis),
            plane(m.w_axis - Vec4::W * NEAR),
        ];
        let half = (c.fov.to_radians() * 0.5).tan();
        let lod = lod.max(0.1);
        let lod_px = (rh * out[1] as f32).sqrt() / (2.0 * half) / lod;
        let focal = rh / (2.0 * half);
        Self { pos: c.pos, view, vp, vp_clean, jitter, frustum, lod_px, lod, res: Vec2::new(rw, rh), focal }
    }

    pub fn sees(&self, mid: Vec3, r: f32) -> bool {
        self.frustum.iter().all(|p| Vec3::from_slice(p).dot(mid) + p[3] >= -r)
    }

    pub fn fill(&self, d: &mut FrameGpu, last: &Last) {
        d.vp = self.vp.to_cols_array();
        d.vp_clean = self.vp_clean.to_cols_array();
        d.vp_prev = last.vp.to_cols_array();
        d.inv_vp = self.vp.inverse().to_cols_array();
        d.inv_vp_prev = last.inv.to_cols_array();
        d.view = self.view.to_cols_array();
        d.frustum = self.frustum;
        d.cam = self.pos.into();
        d.cam_prev = last.cam.into();
        d.jitter = self.jitter.into();
        d.near = NEAR;
        d.lod_px = self.lod_px;
        d.lod = self.lod;
    }
}

fn halton(mut i: u32, b: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f32;
        r += f * (i % b) as f32;
        i /= b;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    const FRAME: f32 = 1.0 / 60.0;
    const REAR: (Vec3, Vec3) = (Vec3::new(0.3, 0.6, 2.0), Vec3::Z);

    struct Seen {
        f: FrameGpu,
        eye: Vec3,
    }
    impl Seen {
        fn new(way: Vec3) -> Self {
            let (pos, target) = (Vec3::new(0.0, 1.6, 6.0), Vec3::new(0.0, 0.7, 0.0));
            let eye = |by: Vec3, n| {
                let c = Camera { pos: pos + by, target: target + by, ..Camera::default() };
                Eye::sized(&c, [[1280, 720], [1920, 1080]], 1.0, n, 8)
            };
            let (old, now) = (eye(-way, 0), eye(Vec3::ZERO, 1));
            let last = Last { vp: old.vp_clean, inv: old.vp.inverse(), cam: old.pos, time: 0.0 };
            let mut f = FrameGpu::zeroed();
            now.fill(&mut f, &last);
            Self { f, eye: pos }
        }
        fn before(&self) -> Mat4 {
            Mat4::from_cols_array(&self.f.vp_prev)
        }
        fn drift(&self, shift: Vec3) -> f32 {
            (self.before() * shift.extend(0.0)).w
        }
        fn off(&self, (p, n): (Vec3, Vec3), shift: Vec3, drift: f32) -> f32 {
            let was = self.before() * (p + shift).extend(1.0);
            let uv = was.truncate().truncate() / was.w;
            let back = |w: f32| {
                let q = Mat4::from_cols_array(&self.f.inv_vp_prev) * uv.extend(NEAR / w).extend(1.0);
                q.truncate() / q.w
            };
            let deep = (self.before() * p.extend(1.0)).w + drift;
            n.dot(back(was.w) - back(deep)).abs()
        }
        fn allowed(&self, p: Vec3) -> f32 {
            p.distance(self.eye) * 0.012 + 0.006
        }
    }

    #[test]
    fn a_body_that_drives_along_with_the_camera_is_found_where_it_was() {
        for way in [Vec3::NEG_Z * 40.0, Vec3::new(9.0, 0.5, -30.0), Vec3::Z * 25.0].map(|v| v * FRAME) {
            let s = Seen::new(way);
            let drift = s.drift(-way);
            assert!(s.off(REAR, -way, drift) < 1e-3, "{way}: {}", s.off(REAR, -way, drift));
            assert!(s.off(REAR, -way, 0.0) > s.allowed(REAR.0) * 3.0, "{way} proves nothing");
        }
    }
    #[test]
    fn a_body_with_a_speed_of_its_own_is_found_too() {
        let s = Seen::new(Vec3::NEG_Z * 40.0 * FRAME);
        for shift in [Vec3::Z * 28.0, Vec3::new(4.0, 0.0, 33.0), Vec3::NEG_Z * 30.0].map(|v| v * FRAME) {
            let off = s.off(REAR, shift, s.drift(shift));
            assert!(off < 1e-3, "{shift}: {off}");
        }
    }
    #[test]
    fn what_stands_still_has_no_drift() {
        let s = Seen::new(Vec3::NEG_Z * 40.0 * FRAME);
        assert_eq!(s.drift(Vec3::ZERO), 0.0);
        assert!(s.off(REAR, Vec3::ZERO, 0.0) < 1e-3);
    }
}

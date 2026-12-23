//! Festkörper, Gelenke und Stoffnetze über das Bild gezeichnet.
use crate::world::World;
use glam::{Mat4, Vec3};

const FAR: f32 = 25.0;
/// Mehr Striche liest niemand mehr
const MOST: usize = 60_000;

impl World {
    pub(crate) fn sketch(&mut self) {
        if !self.yard.sketch {
            return;
        }
        let Self { phys, ui, cam, cloths, .. } = self;
        let view = Mat4::look_at_rh(cam.pos, cam.target, Vec3::Y);
        let k = 540.0 / (cam.fov.to_radians() * 0.5).tan();
        let mut n = 0;
        let mut line = |a: Vec3, b: Vec3, color: [f32; 4]| {
            let (a, b) = (view.transform_point3(a), view.transform_point3(b));
            n += 1;
            if a.z > -0.1 || b.z > -0.1 || n > MOST {
                return;
            }
            let [a, b] = [a, b].map(|p| [ui.width * 0.5 - p.x * k / p.z, 540.0 + p.y * k / p.z]);
            ui.line(a, b, 1.2, color);
        };
        phys.sketch(cam.pos, FAR, &mut line);
        for c in cloths.list.values().filter(|c| c.p.iter().any(|p| p.distance(cam.pos) < FAR)) {
            for (a, b) in c.threads() {
                line(a, b, [0.3, 1.0, 0.45, 0.5]);
            }
        }
    }
}

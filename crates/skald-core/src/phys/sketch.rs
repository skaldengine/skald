//! Körper und Gelenke als Linien, zum Suchen von Fehlern: `world.show_physics = true`.
use super::{Phys, Stone, g};
use glam::Vec3;
use rapier3d::pipeline::{
    DebugRenderBackend, DebugRenderMode, DebugRenderObject, DebugRenderPipeline, DebugRenderStyle,
};
use rapier3d::prelude::*;

/// Netze mit mehr Dreiecken sind im Bild ohnehin zu sehen
const FINE: usize = 1500;
const STILL: [f32; 4] = [0.30, 0.62, 1.0, 0.55];
const LOOSE: [f32; 4] = [1.0, 0.62, 0.12, 0.8];
const ASLEEP: [f32; 4] = [0.5, 0.5, 0.5, 0.5];
const JOINT: [f32; 4] = [1.0, 0.15, 0.85, 1.0];

struct Pen<'a, F: FnMut(Vec3, Vec3, [f32; 4])> {
    phys: &'a Phys,
    eye: Vec3,
    far: f32,
    line: F,
}
impl<F: FnMut(Vec3, Vec3, [f32; 4])> DebugRenderBackend for Pen<'_, F> {
    fn filter_object(&self, o: DebugRenderObject) -> bool {
        match o {
            DebugRenderObject::Collider(_, c) => {
                let b = c.compute_aabb();
                let near = self.eye.clamp(g(b.mins), g(b.maxs)).distance(self.eye) < self.far;
                let mesh = c.shape().as_trimesh().or_else(|| Stone::of(c.shape()).map(Stone::mesh));
                near && mesh.is_none_or(|t| t.indices().len() < FINE) && c.shape().as_heightfield().is_none()
            }
            _ => true,
        }
    }
    fn draw_line(&mut self, o: DebugRenderObject, a: Vector, b: Vector, _: [f32; 4]) {
        let color = match o {
            DebugRenderObject::Collider(_, c) => {
                match c.parent().and_then(|b| self.phys.w.bodies.get(b)).filter(|b| b.is_dynamic()) {
                    Some(b) if b.is_sleeping() => ASLEEP,
                    Some(_) => LOOSE,
                    None => STILL,
                }
            }
            _ => JOINT,
        };
        (self.line)(g(a), g(b), color);
    }
}

impl Phys {
    /// Alles im Umkreis `far` um `eye` als Striche
    pub fn sketch(&self, eye: Vec3, far: f32, line: impl FnMut(Vec3, Vec3, [f32; 4])) {
        let style = DebugRenderStyle { subdivisions: 12, border_subdivisions: 2, ..Default::default() };
        let what = DebugRenderMode::COLLIDER_SHAPES | DebugRenderMode::IMPULSE_JOINTS;
        let mut pen = Pen { phys: self, eye, far, line };
        let mut p = DebugRenderPipeline::new(style, what);
        let w = &self.w;
        p.render_colliders(&mut pen, &w.bodies, &w.colliders);
        p.render_joints(&mut pen, &w.bodies, &w.impulse_joints, &w.multibody_joints);
    }
}

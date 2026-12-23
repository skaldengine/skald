//! Netze: die Formen, die Unity mitbringt, und die aus Modelldateien.
use super::Project;
use crate::project::{shapes, short};
use glam::{Mat4, Vec2, Vec3};
use serde_json::Value;

/// Kennung für alles, was Unity selbst mitbringt
const BUILT_IN: &str = "0000000000000000e000000000000000";

impl Project {
    /// Netz hinter einem Verweis, und was davor noch zu drehen und zu strecken ist
    pub fn mesh(&mut self, v: &Value) -> Option<(usize, Mat4)> {
        let id = super::yaml::id(v);
        if id == 0 {
            return None;
        }
        if v["guid"] == BUILT_IN {
            let (name, s) = match id {
                10202 => ("cube", shapes::cube(Vec3::ONE)),
                10206 => ("cylinder", shapes::tube(0.5, 0.5, 2.0)),
                10207 => ("sphere", shapes::ball(0.5, 1.0)),
                10208 => ("capsule", shapes::capsule(0.5, 2.0)),
                10209 => ("plane", shapes::plane(Vec2::splat(10.0))),
                10210 => {
                    // Schaut in Unity nach hinten
                    let mut s = shapes::quad(Vec2::ONE);
                    let turn = |v: &mut Vec3| *v = Vec3::new(-v.x, v.y, -v.z);
                    s.pos.iter_mut().for_each(turn);
                    s.nor.iter_mut().for_each(turn);
                    ("quad", s)
                }
                _ => {
                    self.stage.lose("These meshes of Unity itself are not known", id.to_string());
                    return None;
                }
            };
            return Some((self.stage.shape(name, &s, None), Mat4::IDENTITY));
        }
        let Some(way) = self.way(v) else {
            let what =
                "Meshes that are stored in the scene or are not in the project are left out. Export them as .fbx";
            self.stage.lose(what, id.to_string());
            return None;
        };
        if way.extension().is_some_and(|e| e.eq_ignore_ascii_case("asset") || e.eq_ignore_ascii_case("mesh")) {
            self.stage.lose("Meshes that Unity has saved itself are left out. Export them as .fbx", short(&way));
            return None;
        }
        let k = self.known(&way)?;
        let only = || (k.model.doc.list("meshes").len() == 1).then_some(0);
        let Some(m) = k.meshes.get(&id).copied().or_else(only) else {
            self.stage.lose("These models have several meshes, and which one is meant is not clear", short(&way));
            return None;
        };
        let by = k.axes.inverse() * Mat4::from_scale(Vec3::splat(k.meta.scale));
        Some((k.model.taken.mesh(m), by))
    }
}

//! Aus der Liste der Dinge wird der Baum der Szene: erst die Modelle, dann jeder Ort, dann, was wo hängt.
use super::{
    Project,
    parts::{Known, MODEL},
    world::World,
    yaml::{Thing, id, numbers, on},
};
use crate::gltf::index;
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;
use std::{collections::HashMap, path::Path, rc::Rc};

/// Ein Modell, das dasteht
struct Stood {
    known: Rc<Known>,
    /// Knoten über allem
    top: usize,
    /// Knoten 0 des Modells
    from: usize,
}
/// Welcher Knoten zu welchem Ding gehört
#[derive(Default)]
pub struct Spots {
    /// Ort (Transform) → Knoten
    places: HashMap<i64, usize>,
    /// Ding (GameObject) → Knoten
    pub things: HashMap<i64, usize>,
    models: HashMap<i64, Stood>,
}
impl Spots {
    /// Knoten eines Teils aus einem Modell
    pub fn part(&self, w: &World, t: &Thing) -> Option<usize> {
        let p = &t.j["part"];
        let s = self.models.get(&w.real(id(&p["model"])))?;
        Some(s.from + index(&p["node"])?)
    }
}
/// Lage, wie Unity sie schreibt. Was fehlt, kommt aus `or`
fn place(j: &Value, or: Mat4) -> Mat4 {
    let (s, q, t) = mirror(or).to_scale_rotation_translation();
    let t = numbers(&j["m_LocalPosition"], ["x", "y", "z"], t.to_array());
    let q = Quat::from_array(numbers(&j["m_LocalRotation"], ["x", "y", "z", "w"], q.to_array()));
    let s = numbers(&j["m_LocalScale"], ["x", "y", "z"], s.to_array());
    let q = if q.length() > 1e-6 { q.normalize() } else { Quat::IDENTITY };
    mirror(Mat4::from_scale_rotation_translation(s.into(), q, t.into()))
}
/// Von linkshändig zu rechtshändig und zurück: x dreht sich um
fn mirror(m: Mat4) -> Mat4 {
    let x = Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0));
    x * m * x
}
fn stretched(m: Mat4, by: f32) -> Mat4 {
    Mat4 { w_axis: (m.w_axis.truncate() * by).extend(1.0), ..m }
}

impl Project {
    /// Alles hinstellen. Zurück kommt der oberste Knoten
    pub fn build(&mut self, w: &World, name: &str) -> usize {
        let top = self.stage.node(name, Mat4::IDENTITY);
        let mut s = Spots::default();
        for t in w.all(MODEL) {
            let Some(known) = t.j["way"].as_str().and_then(|p| self.known(Path::new(p))) else { continue };
            let own = self.stage.node("", Mat4::IDENTITY);
            let from = self.stage.doc.list("nodes").len();
            for n in self.stage.stand(&known.model) {
                self.stage.hang(n, own);
            }
            s.models.insert(t.id, Stood { known, top: own, from });
        }
        let places: Vec<&Thing> = w.all(4).chain(w.all(224)).collect();
        for t in &places {
            let go = w.real(id(&t.j["m_GameObject"]));
            let called = w.things.get(&go).and_then(|g| g.j["m_Name"].as_str()).unwrap_or_default();
            let node = if t.j["part"].is_null() {
                self.stage.node(called, place(&t.j, Mat4::IDENTITY))
            } else {
                let Some(m) = s.models.get(&w.real(id(&t.j["part"]["model"]))) else { continue };
                self.part(m, t, called)
            };
            s.places.insert(t.id, node);
            s.things.insert(go, node);
        }
        for t in &places {
            // Was in einem Modell hängt, hängt schon
            if !t.j["part"].is_null() && t.j["top"] != true {
                continue;
            }
            let Some(node) = s.places.get(&t.id) else { continue };
            let up = s.places.get(&w.real(id(&t.j["m_Father"]))).filter(|u| *u != node);
            self.stage.hang(*node, up.copied().unwrap_or(top));
        }
        for t in w.all(1).filter(|t| !on(&t.j["m_IsActive"], true)) {
            if let Some(n) = s.things.get(&t.id) {
                self.stage.show(*n, false);
            }
        }
        self.fill(w, &s);
        top
    }
    /// Ort in einem Modell. Zurück kommt der Knoten, der ihm in Unity entspricht
    fn part(&mut self, m: &Stood, t: &Thing, called: &str) -> usize {
        let (k, by) = (&m.known, m.known.meta.scale);
        let moved = ["m_LocalPosition", "m_LocalRotation", "m_LocalScale"].iter().any(|k| !t.j[*k].is_null());
        let back = k.axes.inverse();
        if t.j["top"] == true {
            *self.stage.at(m.top, "name") = called.into();
            let big = Mat4::from_scale(Vec3::splat(by));
            let Some(n) = k.root() else {
                self.stage.place(m.top, place(&t.j, Mat4::IDENTITY) * big);
                return m.top;
            };
            // Unity setzt den einzigen obersten Knoten an die Stelle des Modells. Sein Ort steht deshalb am Knoten
            // darüber, und in ihm bleibt nur, was die Datei gegenüber Unity gedreht hat
            let own = k.local(n);
            let at = place(&t.j, stretched(own * k.axes, by));
            if k.moving.contains(&n) {
                self.stage.place(m.top, at * back * big * own.inverse());
            } else {
                self.stage.place(m.top, at);
                self.stage.place(m.from + n, back * big);
            }
            return m.top;
        }
        let Some(n) = index(&t.j["part"]["node"]) else { return m.top };
        if moved {
            // Unter einem obersten Knoten zählen die Achsen der Datei, an ihm selbst schon die von Unity
            let front = if k.is_top(n) { Mat4::IDENTITY } else { k.axes };
            let own = place(&t.j, stretched(front.inverse() * k.local(n) * k.axes, by));
            self.stage.place(m.from + n, front * stretched(own, 1.0 / by) * back);
        }
        m.from + n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn left_becomes_right_and_back() {
        let m = Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 2.0, 3.0),
            Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.2),
            Vec3::new(1.0, 2.0, 3.0),
        );
        assert!(place(&Value::Null, m).abs_diff_eq(m, 1e-4), "nothing said, nothing changes");
        // Eine Vierteldrehung nach rechts zeigt in Unity von +z nach +x, das ist hier −x
        let turn = json!({"m_LocalPosition": {"x": "4", "y": "0", "z": "1"},
            "m_LocalRotation": {"x": "0", "y": "0.70710677", "z": "0", "w": "0.70710677"}});
        let p = place(&turn, Mat4::IDENTITY);
        assert!(p.transform_vector3(Vec3::Z).distance(Vec3::NEG_X) < 1e-4);
        assert!(p.w_axis.truncate().distance(Vec3::new(-4.0, 0.0, 1.0)) < 1e-4);
    }
}

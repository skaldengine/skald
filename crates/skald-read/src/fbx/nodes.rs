//! Knoten mit ihrer Lage, dazu Lampen, Kameras und die gröberen Fassungen einer Gruppe.
use super::{Build, name, three};
use anyhow::Result;
use glam::{Quat, Vec3};
use serde_json::{Value, json};
use ufbx::{ElementType, Exporter, Light, LightType, Node, ProjectionMode};

impl<'a> Build<'a> {
    pub fn nodes(&mut self) -> Result<()> {
        let scene: &'a ufbx::Scene = self.scene;
        // Die Nummer eines Knotens ist in Eingabe und Ausgabe dieselbe
        let mut all: Vec<Value> = vec![];
        for n in &scene.nodes {
            let mut j = node(n);
            if let Some(made) = n.mesh.as_ref().map(|m| self.mesh(n, m)).transpose()?.flatten() {
                j["mesh"] = made.mesh.into();
                if let Some(s) = made.skin {
                    j["skin"] = s.into();
                }
            }
            all.push(j);
        }
        let hide = |n: &mut Value| n["extensions"]["KHR_node_visibility"] = json!({"visible": false});
        for n in scene.nodes.iter().filter(|n| n.attrib_type == ElementType::LodGroup) {
            for c in n.children.iter().skip(1) {
                all.get_mut(c.element.typed_id as usize).into_iter().for_each(hide);
            }
            self.note(format!("'{}' has coarser versions, they are left out: Skald makes its own", name(&n.element)));
        }
        let mut lights = vec![];
        for (i, n) in scene.nodes.iter().enumerate() {
            let Some(l) = n.light.as_ref().and_then(|l| self.lamp(l)) else { continue };
            // Lampen scheinen in glTF nach −z, hier meistens nach −y
            let to = Vec3::from(three(&n.light.as_ref().map_or(ufbx::Vec3::default(), |l| l.local_direction)));
            let turn = Quat::from_rotation_arc(Vec3::NEG_Z, to.normalize_or(Vec3::NEG_Y));
            lights.push(l);
            let light = json!({"name": name(&n.element), "rotation": turn.to_array(),
                "extensions": {"KHR_lights_punctual": {"light": lights.len() - 1}}});
            hang(&mut all, i, light);
        }
        let mut cameras: Vec<Value> = vec![];
        for (i, n) in scene.nodes.iter().enumerate() {
            let Some(c) = n.camera.as_ref().filter(|c| c.projection_mode == ProjectionMode::Perspective) else {
                continue;
            };
            // Kameras schauen in FBX nach +x
            let turn = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
            cameras.push(json!({"type": "perspective", "perspective": {"yfov": c.field_of_view_deg.y.to_radians()}}));
            let own = json!({"name": name(&n.element), "rotation": turn.to_array(), "camera": cameras.len() - 1});
            hang(&mut all, i, own);
        }
        self.doc.j["cameras"] = cameras.into();
        if !lights.is_empty() {
            self.doc.j["extensions"]["KHR_lights_punctual"]["lights"] = lights.into();
        }
        self.doc.j["nodes"] = all.into();
        self.doc.j["scenes"] = json!([{"nodes": [scene.root_node.element.typed_id]}]);
        Ok(())
    }
    fn lamp(&mut self, l: &Light) -> Option<Value> {
        let blender = matches!(self.scene.metadata.exporter, Exporter::BlenderBinary | Exporter::BlenderAscii);
        // Blender schreibt Watt, das ist ein Vielfaches von Lumen. Andere schreiben Prozent von irgendetwas
        let candela = if blender { 683.0 / (4.0 * std::f64::consts::PI) } else { 100.0 };
        if !blender {
            self.note("FBX does not say how bright a lamp is in candela. Check the power of the lamps in the prefab");
        }
        let mut j = json!({"name": name(&l.element), "color": three(&l.color), "intensity": l.intensity * candela});
        j["type"] = match l.type_ {
            LightType::Point | LightType::Volume => "point",
            LightType::Directional => "directional",
            LightType::Spot | LightType::Area => "spot",
        }
        .into();
        if l.type_ == LightType::Spot {
            let half = |x: f64| (x / 2.0).clamp(0.0, 89.0).to_radians();
            j["spot"] = json!({"innerConeAngle": half(l.inner_angle), "outerConeAngle": half(l.outer_angle.max(2.0))});
        } else if l.type_ == LightType::Area {
            j["spot"] = json!({"innerConeAngle": 0.0, "outerConeAngle": 1.4});
        }
        Some(j).filter(|_| l.intensity > 0.0 && l.cast_light)
    }
}
/// Ein neuer Knoten unter dem Knoten `at`
fn hang(all: &mut Vec<Value>, at: usize, new: Value) {
    let own = all.len();
    all.push(new);
    if let Some(c) = all[at]["children"].as_array_mut() {
        c.push(own.into());
    }
}
fn node(n: &Node) -> Value {
    let t = &n.local_transform;
    let children: Vec<u32> = n.children.iter().map(|c| c.element.typed_id).collect();
    let r = &t.rotation;
    let mut j = json!({"name": name(&n.element), "children": children, "translation": three(&t.translation),
        "rotation": [r.x, r.y, r.z, r.w], "scale": three(&t.scale)});
    if !n.visible {
        j["extensions"]["KHR_node_visibility"] = json!({"visible": false});
    }
    j
}

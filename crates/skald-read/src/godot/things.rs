//! Was ein Knoten ist: Netz, Lampe, Kamera, Körper oder etwas, das es hier anders gibt.
use super::{
    Project,
    file::File,
    mesh::{Body, form, number},
    nodes::lie,
    text::{Part, Value},
};
use crate::{gltf::index, project::linear};
use serde_json::json;
use std::rc::Rc;

/// Candela je Einheit der Stärke. So hell wie die Lampen von Skald: Die Sonne von Godot hat 1, die von Skald 8
const CANDELA: f32 = 80.0;
/// Nur ein Ort, oder Skald braucht es nicht: Licht, Verdeckung und Wege rechnet es selbst
const PLAIN: [&str; 37] = [
    "Node",
    "Node3D",
    "Spatial",
    "Marker3D",
    "Position3D",
    "StaticBody3D",
    "StaticBody",
    "AnimatableBody3D",
    "CharacterBody3D",
    "KinematicBody",
    "NavigationRegion3D",
    "NavigationMeshInstance",
    "NavigationObstacle3D",
    "NavigationAgent3D",
    "NavigationAgent",
    "VisibleOnScreenNotifier3D",
    "VisibleOnScreenEnabler3D",
    "VisibilityNotifier",
    "VisibilityEnabler",
    "ReflectionProbe",
    "VoxelGI",
    "GIProbe",
    "LightmapGI",
    "LightmapProbe",
    "BakedLightmap",
    "OccluderInstance3D",
    "Occluder",
    "Timer",
    "SpringArm3D",
    "SpringArm",
    "RayCast3D",
    "RayCast",
    "ShapeCast3D",
    "BoneAttachment3D",
    "BoneAttachment",
    "Skeleton3D",
    "Skeleton",
];

impl Project {
    /// Alles, was unter dem Knoten steht, auf ihn übertragen. `up`: sein Elternknoten, wenn er hier entsteht
    pub fn fill(&mut self, f: &Rc<File>, p: &Part, node: usize, up: Option<usize>) {
        let name = p.name("name");
        if let Some(m) = p.body.get("transform").and_then(lie) {
            self.stage.place(node, m);
        }
        if let Some(Value::Flag(yes)) = p.body.get("visible") {
            self.stage.show(node, *yes);
        }
        if let Some(v) = p.body.get("script").filter(|v| **v != Value::None) {
            let way = Self::way(f, v);
            let what = "Scripts are left out. Write what they do in Luau, see skald docs scripting";
            self.stage.lose(what, way.map_or_else(|| name.into(), |w| crate::project::short(&w)));
        }
        let kind = self.kinds.get(&node).cloned().unwrap_or_default();
        // Wer nur etwas ändert, nennt seine Art nicht
        let new = !p.name("type").is_empty();
        match kind.as_str() {
            "MeshInstance3D" | "MeshInstance" => {
                if let Some(v) = p.body.get("mesh") {
                    self.put(f, v, node);
                }
                self.wear(f, p, node);
            }
            // Ein Knoten aus einem Modell
            "" => self.wear(f, p, node),
            "MultiMeshInstance3D" | "MultiMeshInstance" => {
                if let Some(v) = p.body.get("multimesh") {
                    self.many(f, v, node, name);
                }
                self.wear(f, p, node);
            }
            "OmniLight3D" | "OmniLight" | "SpotLight3D" | "SpotLight" | "DirectionalLight3D" | "DirectionalLight"
            | "Camera3D" | "Camera" => {
                let mut all = self.values.remove(&node).unwrap_or_default();
                all.body.extend(p.body.iter().map(|(k, v)| (k.clone(), v.clone())));
                match &kind[..3] {
                    "Cam" => self.camera(&all, node, f.old(), name),
                    "Omn" => self.light(&all, node, "point"),
                    "Spo" => self.light(&all, node, "spot"),
                    _ => self.light(&all, node, "directional"),
                }
                self.values.insert(node, all);
            }
            "CollisionShape3D" | "CollisionShape" => self.body(f, p, node, up),
            k if new && k.starts_with("CSG") => self.solid(f, p, node, k),
            k if new => self.other(k, name),
            _ => {}
        }
    }
    /// Ein Netz an einen Knoten
    fn put(&mut self, f: &Rc<File>, v: &Value, node: usize) {
        match self.mesh(f, v) {
            Some(Body::Mesh(m)) => *self.stage.at(node, "mesh") = m.into(),
            Some(Body::Model(m)) => {
                for n in self.stage.stand(&m) {
                    self.stage.hang(n, node);
                }
            }
            None => {}
        }
    }
    /// Materialien, die der Knoten seinem Netz gibt
    fn wear(&mut self, f: &Rc<File>, p: &Part, node: usize) {
        let whole = p.body.get("material_override").and_then(|v| self.look(f, v));
        let place = |k: &str| {
            let k = k.strip_prefix("surface_material_override/").or(k.strip_prefix("material/"))?;
            k.parse::<usize>().ok()
        };
        let mut own: Vec<(usize, &Value)> = p.body.iter().filter_map(|(k, v)| Some((place(k)?, v))).collect();
        own.sort_by_key(|o| o.0);
        let own: Vec<(usize, usize)> = own.into_iter().filter_map(|(k, v)| Some((k, self.look(f, v)?))).collect();
        if whole.is_none() && own.is_empty() {
            return;
        }
        let mesh = |s: &Self, n: usize| index(&s.stage.doc.list("nodes")[n]["mesh"]);
        let all = if mesh(self, node).is_some() { vec![node] } else { self.stage.below(node) };
        let mut from = 0;
        for n in all {
            let Some(m) = mesh(self, n) else { continue };
            let parts = self.stage.doc.list("meshes").get(m).and_then(|m| m["primitives"].as_array());
            let to = from + parts.map_or(0, Vec::len);
            let one = |k: usize| whole.or(own.iter().find(|o| o.0 == k).map(|o| o.1));
            let m = self.stage.dress(m, (from..to).map(one).collect());
            *self.stage.at(n, "mesh") = m.into();
            from = to;
        }
    }
    fn camera(&mut self, p: &Part, node: usize, old: bool, name: &str) {
        if number(p, "projection", 0.0) != 0.0 {
            self.stage.lose("Cameras without perspective are left out", name);
            return;
        }
        self.stage.camera(node, number(p, "fov", if old { 70.0 } else { 75.0 }));
    }
    fn light(&mut self, p: &Part, node: usize, kind: &str) {
        let [r, g, b, _] = p.body.get("light_color").and_then(Value::numbers).unwrap_or([1.0; 4]);
        let power = number(p, "light_energy", 1.0) * CANDELA;
        if p.body.get("light_negative") == Some(&Value::Flag(true)) || power <= 0.0 {
            return;
        }
        let mut l = json!({"type": kind, "color": [linear(r), linear(g), linear(b)], "intensity": power});
        match kind {
            "point" => l["range"] = json!(number(p, "omni_range", 5.0)),
            "spot" => {
                l["range"] = json!(number(p, "spot_range", 5.0));
                let wide = number(p, "spot_angle", 45.0).clamp(1.0, 89.0).to_radians();
                // In Godot wird es von der Mitte an gleichmäßig dunkler
                l["spot"] = json!({"innerConeAngle": wide * 0.4, "outerConeAngle": wide});
            }
            _ => {}
        }
        self.stage.lamp(node, l);
    }
    /// Ein Körper zum Dagegenstoßen. Skald erkennt ihn am Namen
    fn body(&mut self, f: &Rc<File>, p: &Part, node: usize, up: Option<usize>) {
        let of = up.and_then(|u| self.kinds.get(&u)).map_or("", String::as_str);
        // Ein Bereich sagt selbst, dass er fehlt, und wer läuft, stünde sonst als Säule im Weg
        let soft = ["Area", "CharacterBody", "KinematicBody"].iter().any(|k| of.starts_with(k));
        let off = p.body.get("disabled") == Some(&Value::Flag(true));
        // Ändert eine andere Szene die Form, dann nur, wenn schon eine da ist
        if soft || off || up.is_none() && self.stage.at(node, "mesh").is_null() {
            return;
        }
        let Some(of) = p.body.get("shape").and_then(|v| self.of(f, v)) else { return };
        let shape = &of.file.parts[of.part];
        let Some(s) = form(of.file.kind(of.part), shape, of.file.old()) else {
            let what = "These bodies have a shape the import does not know. What belongs to them collides with its own";
            self.stage.lose(what, of.file.called(of.part));
            return;
        };
        let mesh = self.stage.shape(&of.file.name_of(shape), &s, None);
        *self.stage.at(node, "mesh") = mesh.into();
        *self.stage.at(node, "name") = format!("{}-colonly", p.name("name")).into();
        self.bodies.extend(up);
    }
    /// Aus einfachen Formen gebaut (CSG)
    fn solid(&mut self, f: &Rc<File>, p: &Part, node: usize, kind: &str) {
        if kind.starts_with("CSGCombiner") {
            return;
        }
        if number(p, "operation", 0.0) != 0.0 {
            let what = "Shapes that cut a piece out of others (CSG) are left out. Bake the mesh in Godot and export it";
            self.stage.lose(what, p.name("name"));
            return;
        }
        let look = p.body.get("material").and_then(|v| self.look(f, v));
        if kind.starts_with("CSGMesh") {
            if let Some(v) = p.body.get("mesh") {
                self.put(f, v, node);
            }
            if let Some(m) = index(self.stage.at(node, "mesh")) {
                let parts = self.stage.doc.list("meshes")[m]["primitives"].as_array().map_or(0, Vec::len);
                let m = self.stage.dress(m, vec![look; parts]);
                *self.stage.at(node, "mesh") = m.into();
            }
            return;
        }
        match form(kind, p, f.old()) {
            Some(s) => {
                let m = self.stage.shape(p.name("name"), &s, look);
                *self.stage.at(node, "mesh") = m.into();
            }
            None => {
                self.stage.lose("These shapes (CSG) are left out. Bake the mesh in Godot and export it", p.name("name"))
            }
        }
    }
    /// Was es in Skald anders gibt
    fn other(&mut self, kind: &str, name: &str) {
        if PLAIN.contains(&kind) {
            return;
        }
        let what = match kind {
            "RigidBody3D" | "RigidBody" | "VehicleBody3D" | "VehicleBody" => {
                "Things that fall stand still. Give them a mass, see skald docs scene-format"
            }
            "Area3D" | "Area" => {
                "Areas that notice who enters are left out. Use parts.trigger, see skald docs building-blocks"
            }
            "AnimationPlayer" | "AnimationTree" => {
                "Animations made in Godot are left out, those inside a model come along. See skald docs cutscenes"
            }
            "WorldEnvironment" => "Sky, fog and tone are left out. Set them in [env], see skald docs scene-format",
            k if k.contains("Particles") => "Particles are left out. Describe them again, see skald docs effects",
            k if k.starts_with("AudioStream") => "Sounds are left out. Set them again, see skald docs sound",
            "GridMap" => "GridMaps are left out. Use [[place]] for many equal things, see skald docs scene-format",
            _ => {
                let what = "Nodes of these kinds are left out. What hangs below them comes along";
                return self.stage.lose(what, kind);
            }
        };
        self.stage.lose(what, name);
    }
}

//! Netze: Formen, die Godot selbst rechnet, und solche aus Modelldateien. Dazu die Körper zum Dagegenstoßen.
use super::{Project, file::File, text::Part, text::Value};
use crate::project::{
    Model,
    shapes::{self, Shape},
    short,
};
use glam::{Mat4, Vec2, Vec3};
use serde_json::json;
use std::{path::Path, rc::Rc};

/// Was an einem Knoten hängen kann
#[derive(Clone)]
pub enum Body {
    Mesh(usize),
    /// Eine Datei wie `.obj`, die für Godot ein einziges Netz ist
    Model(Rc<Model>),
}
pub fn number(p: &Part, key: &str, or: f32) -> f32 {
    p.body.get(key).and_then(Value::number).unwrap_or(or)
}
fn three(p: &Part, key: &str, or: f32) -> Vec3 {
    p.body.get(key).and_then(Value::numbers::<3>).unwrap_or([or; 3]).into()
}
fn two(p: &Part, key: &str, or: f32) -> Vec2 {
    p.body.get(key).and_then(Value::numbers::<2>).unwrap_or([or; 2]).into()
}
/// Form zu einer Art von Netz, von Körper oder von CSG-Knoten, mit den Vorgaben von Godot 4 oder denen von Godot 3 (`old`)
pub fn form(kind: &str, p: &Part, old: bool) -> Option<Shape> {
    let n = |key: &str, or: f32| number(p, key, or);
    let twice = if old { 2.0 } else { 1.0 };
    Some(match kind {
        "BoxMesh" | "BoxShape3D" | "CSGBox3D" => shapes::cube(three(p, "size", 1.0)),
        "CubeMesh" => shapes::cube(three(p, "size", 2.0)),
        "BoxShape" => shapes::cube(three(p, "extents", 1.0) * 2.0),
        "CSGBox" => shapes::cube(Vec3::new(n("width", 2.0), n("height", 2.0), n("depth", 2.0))),
        "SphereMesh" => shapes::ball(n("radius", 0.5 * twice), n("height", twice)),
        "SphereShape3D" | "CSGSphere3D" | "SphereShape" | "CSGSphere" => {
            let r = n("radius", 0.5 * twice);
            shapes::ball(r, 2.0 * r)
        }
        "CylinderMesh" => shapes::tube(n("top_radius", 0.5 * twice), n("bottom_radius", 0.5 * twice), n("height", 2.0)),
        "CylinderShape3D" | "CSGCylinder3D" | "CylinderShape" | "CSGCylinder" => {
            let h = if kind == "CSGCylinder" { 1.0 } else { 2.0 };
            let (r, h) = (n("radius", 0.5 * twice), n("height", h));
            shapes::tube(if p.body.get("cone") == Some(&Value::Flag(true)) { 0.0 } else { r }, r, h)
        }
        // Godot 3 legt sie entlang z und zählt nur das gerade Stück
        "CapsuleMesh" | "CapsuleShape" if old => {
            let r = n("radius", 1.0);
            let mut s = shapes::capsule(r, n("mid_height", n("height", 1.0)) + 2.0 * r);
            let lie = |v: &mut Vec3| *v = Vec3::new(v.x, -v.z, v.y);
            s.pos.iter_mut().for_each(lie);
            s.nor.iter_mut().for_each(lie);
            s
        }
        "CapsuleMesh" | "CapsuleShape3D" => shapes::capsule(n("radius", 0.5), n("height", 2.0)),
        "PlaneMesh" => match n("orientation", 1.0) as i32 {
            2 => shapes::quad(two(p, "size", 2.0)),
            _ => shapes::plane(two(p, "size", 2.0)),
        },
        "QuadMesh" => shapes::quad(two(p, "size", 1.0)),
        "PrismMesh" => shapes::prism(three(p, "size", twice), n("left_to_right", 0.5)),
        "TorusMesh" => shapes::torus(n("inner_radius", 0.5), n("outer_radius", 1.0)),
        "CSGTorus3D" => shapes::torus(n("inner_radius", 0.5), n("outer_radius", 1.0)),
        "CSGTorus" => shapes::torus(n("inner_radius", 2.0), n("outer_radius", 3.0)),
        "ConcavePolygonShape3D" | "ConcavePolygonShape" => loose(p.body.get("data")?)?,
        _ => return None,
    })
}
/// Dreiecke, je drei Ecken hintereinander
fn loose(v: &Value) -> Option<Shape> {
    let Value::Call(_, v) = v else { return None };
    let v: Vec<f32> = v.iter().map(Value::number).collect::<Option<_>>()?;
    let pos: Vec<Vec3> = v.chunks_exact(3).map(Vec3::from_slice).collect();
    let nor = |t: &[Vec3]| [(t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y); 3];
    let n = pos.len() / 3 * 3;
    Some(Shape {
        nor: pos.chunks_exact(3).flat_map(nor).collect(),
        uv: vec![Vec2::ZERO; n],
        idx: (0..n as u32).collect(),
        pos: pos[..n].to_vec(),
    })
    .filter(|s| !s.idx.is_empty())
}

impl Project {
    /// Netz hinter einem Verweis
    pub fn mesh(&mut self, f: &Rc<File>, v: &Value) -> Option<Body> {
        let way = Self::way(f, v);
        if let Some(p) = way.as_deref().filter(|p| !text(p)) {
            let end = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            if end == "obj" {
                return self.stage.model(p).map(Body::Model);
            }
            let what =
                "These meshes are binary resources and are left out. Export them as .glb or place the model itself";
            self.stage.lose(what, short(p));
            return None;
        }
        let of = self.of(f, v)?;
        if let Some(m) = self.meshes.get(&of.key) {
            return m.clone();
        }
        let p = &of.file.parts[of.part];
        let new = match form(of.file.kind(of.part), p, of.file.old()) {
            Some(s) => {
                let look = p.body.get("material").and_then(|v| self.look(&of.file, v));
                Some(self.stage.shape(&of.file.name_of(p), &s, look))
            }
            None => {
                let what = "These meshes are stored inside a scene or drawn by Godot and are left out. Export the scene \
                            as .glb from Godot (Scene > Export As) and import that for them";
                self.stage.lose(what, of.file.called(of.part));
                None
            }
        };
        let new = new.map(Body::Mesh);
        self.meshes.insert(of.key, new.clone());
        new
    }
    /// Dasselbe Netz an vielen Stellen (MultiMesh), etwa Gras: je Stelle drei Zeilen einer Lage, dann vielleicht Farben
    pub fn many(&mut self, f: &Rc<File>, v: &Value, node: usize, name: &str) {
        let Some(of) = self.of(f, v) else { return };
        let p = &of.file.parts[of.part];
        let mesh = p.body.get("mesh").and_then(|v| self.mesh(&of.file, v));
        let on = |key: &str| if p.body.get(key) == Some(&Value::Flag(true)) { 4 } else { 0 };
        let width = 12 + on("use_colors") + on("use_custom_data");
        let rows: Option<Vec<f32>> = match p.body.get("buffer") {
            Some(Value::Call(_, v)) => v.iter().map(Value::number).collect(),
            _ => None,
        };
        let rows = rows.filter(|r| !r.is_empty() && r.len() % width == 0);
        let (Some(Body::Mesh(mesh)), Some(rows)) = (mesh, rows) else {
            let what = "These MultiMeshes cannot be read and are left out. Give them a mesh of Godot, or place the \
                        model itself many times";
            self.stage.lose(what, name);
            return;
        };
        let (mut at, mut turn, mut size) = (vec![], vec![], vec![]);
        for r in rows.chunks_exact(width) {
            let m = Mat4::from_cols_array_2d(&[
                [r[0], r[4], r[8], 0.0],
                [r[1], r[5], r[9], 0.0],
                [r[2], r[6], r[10], 0.0],
                [r[3], r[7], r[11], 1.0],
            ]);
            // Auf nichts zusammengedrückt: So versteckt man einzelne
            if m.determinant().abs() < 1e-12 {
                continue;
            }
            let (s, q, t) = m.to_scale_rotation_translation();
            at.extend(t.to_array());
            turn.extend(q.normalize().to_array());
            size.extend(s.to_array());
        }
        if at.is_empty() {
            return;
        }
        let d = &mut self.stage.doc;
        let own = json!({"TRANSLATION": d.add_floats(3, &at), "ROTATION": d.add_floats(4, &turn),
            "SCALE": d.add_floats(3, &size)});
        *self.stage.at(node, "mesh") = mesh.into();
        self.stage.extend(node, "EXT_mesh_gpu_instancing", json!({"attributes": own}));
    }
}
/// Eine Datei, in der Text steht und kein Modell
fn text(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("tres"))
}

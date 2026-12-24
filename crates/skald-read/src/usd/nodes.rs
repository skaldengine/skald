//! Aus dem Baum der Datei werden Knoten mit ihrer Lage. Was an ihnen hängt, folgt danach, wenn alle da sind.
use super::{
    DEEP, MOST, Prim, below,
    compose::Whole,
    files::Files,
    look::{Look, Which},
    mesh, place,
    skin::Bones,
};
use crate::{
    gltf::Doc,
    project::{Stage, shapes},
};
use anyhow::{Result, ensure};
use glam::{Mat4, Quat, Vec2, Vec3};
use serde_json::json;
use std::{collections::HashMap, f32::consts::FRAC_PI_2, iter::successors, rc::Rc};

/// Etwas aus der Datei an seinem Knoten
pub struct Thing<'a> {
    pub path: String,
    pub prim: &'a Prim,
    pub node: usize,
    /// Es oder etwas darüber ist ausgeblendet
    dark: bool,
}
pub struct Build<'a> {
    pub files: Files,
    pub out: Stage,
    pub all: HashMap<String, &'a Prim>,
    /// Pfad → Knoten, bei Kopien der erste
    pub nodes: HashMap<String, usize>,
    root: usize,
    things: Vec<Thing<'a>>,
    pub blender: bool,
    pub rate: f64,
    pub meshes: HashMap<mesh::Which, Option<mesh::Made>>,
    pub looks: HashMap<Which, Look>,
    pub bones: HashMap<String, Option<Rc<Bones>>>,
    /// Ecken aller Netze bisher
    pub corners: usize,
}

/// Sie gehören zu etwas anderem und stehen nicht in der Szene
fn idle(p: &Prim) -> bool {
    match p.kind.as_str() {
        "Material"
        | "Shader"
        | "NodeGraph"
        | "GeomSubset"
        | "BlendShape"
        | "SkelAnimation"
        | "RenderSettings"
        | "RenderProduct"
        | "RenderVar"
        | "SkelPackedJointAnimation" => true,
        "Scope" => p.children.iter().all(idle),
        _ => false,
    }
}
fn index<'a>(p: &'a Prim, path: &str, all: &mut HashMap<String, &'a Prim>) {
    for c in &p.children {
        let at = below(path, &c.name);
        index(c, &at, all);
        all.insert(at, c);
    }
}
pub fn build(files: Files, whole: &Whole, stem: &str) -> Result<Doc> {
    let mut all = HashMap::new();
    index(&whole.root, "/", &mut all);
    let mut x = Build {
        files,
        out: Stage::new(),
        all,
        nodes: HashMap::new(),
        root: 0,
        things: vec![],
        blender: whole.about.contains("Blender"),
        rate: whole.rate,
        meshes: HashMap::new(),
        looks: HashMap::new(),
        bones: HashMap::new(),
        corners: 0,
    };
    for (what, at) in std::mem::take(&mut x.files.lost) {
        x.out.lose(what, at);
    }
    let meters = whole.meters.filter(|m| (1e-6..1e6).contains(m));
    if meters.is_none() {
        x.note("The file does not say how long a unit is, 1 cm is assumed. If the size is wrong, set it with --scale");
    }
    let turn = if whole.z_up { Mat4::from_rotation_x(-FRAC_PI_2) } else { Mat4::IDENTITY };
    x.root = x.out.node(stem, turn * Mat4::from_scale(Vec3::splat(meters.unwrap_or(0.01) as f32)));
    for c in &whole.root.children {
        x.grow(c, below("/", &c.name), x.root, false, 0)?;
    }
    let things = std::mem::take(&mut x.things);
    for t in &things {
        x.fill(t)?;
    }
    x.moves(&things, stem);
    let root = x.root;
    x.out.done(stem, root)
}
impl<'a> Build<'a> {
    pub fn note(&mut self, n: impl Into<String>) {
        self.out.doc.notes.insert(n.into());
    }
    /// Das Ding an diesem Pfad und alle darüber
    pub fn above<'p>(&self, path: &'p str) -> impl Iterator<Item = (&'p str, &'a Prim)> {
        let up = |p: &&'p str| p.rfind('/').filter(|i| *i > 0).map(|i| &p[..i]);
        successors(Some(path), up).filter_map(move |p| Some((p, *self.all.get(p)?)))
    }
    /// Ein Knoten für ein Ding und alle darunter
    fn grow(&mut self, p: &'a Prim, path: String, up: usize, dark: bool, deep: usize) -> Result<()> {
        ensure!(deep <= DEEP, "more than {DEEP} things hang below each other. Does something contain itself?");
        ensure!(self.things.len() < MOST, "more than {MOST} things stand in the scene. Split it");
        if idle(p) {
            return Ok(());
        }
        let (at, free) = place::local(p, None);
        let node = self.out.node(&p.name, at.as_mat4());
        self.out.hang(node, if free { self.root } else { up });
        let hidden = p.text("visibility") == Some("invisible") || matches!(p.text("purpose"), Some("guide" | "proxy"));
        if hidden {
            self.out.show(node, false);
        }
        let dark = dark || hidden;
        self.nodes.entry(path.clone()).or_insert(node);
        if p.kind == "PointInstancer" {
            self.swarm(p, node, dark, deep)?;
        } else {
            for c in &p.children {
                self.grow(c, below(&path, &c.name), node, dark, deep + 1)?;
            }
        }
        self.things.push(Thing { path, prim: p, node, dark });
        Ok(())
    }
    /// Dasselbe an vielen Orten
    fn swarm(&mut self, p: &'a Prim, node: usize, dark: bool, deep: usize) -> Result<()> {
        let kinds: &'a [String] = p.props.get("prototypes").map_or(&[], |k| &k.links);
        let ids = |n: &str| p.value(n).map(|v| v.ids()).unwrap_or_default();
        let (which, own, gone) = (ids("protoIndices"), ids("ids"), ids("invisibleIds"));
        let pos = p.value("positions").map(|v| v.rows::<3>()).unwrap_or_default();
        let sizes = p.value("scales").map(|v| v.rows::<3>()).unwrap_or_default();
        let turns = p.value("orientations").map_or(&[][..], |v| &v.nums);
        for (k, (kind, pos)) in which.iter().zip(&pos).enumerate() {
            if gone.contains(own.get(k).unwrap_or(&k)) {
                continue;
            }
            let Some(path) = kinds.get(*kind) else { continue };
            let Some(prim) = self.all.get(path).copied() else {
                self.out.lose("These patterns of a swarm do not exist", path);
                continue;
            };
            let turn = turns.get(4 * k..4 * k + 4).map_or(Quat::IDENTITY, |q| place::turn(q).as_quat());
            let size = Vec3::from(sizes.get(k).copied().unwrap_or([1.0; 3]));
            let n = self.out.doc.list("nodes").len();
            ensure!(n < MOST, "more than {MOST} things stand in the scene. Split it");
            let at = Mat4::from_scale_rotation_translation(size, turn, (*pos).into());
            let one = self.out.node(&format!("{}_{k}", prim.name), at);
            self.out.hang(one, node);
            self.grow(prim, path.clone(), one, dark, deep + 1)?;
        }
        Ok(())
    }
    /// Was an einem Knoten hängt
    fn fill(&mut self, t: &Thing<'a>) -> Result<()> {
        let kind = t.prim.kind.as_str();
        // Knochen braucht auch, wer sie nicht sieht
        if kind == "Skeleton" {
            self.bones(&t.path);
        }
        if t.dark {
            return Ok(());
        }
        match kind {
            "Mesh" => {
                if let Some(m) = self.mesh(t)? {
                    *self.out.at(t.node, "mesh") = m.mesh.into();
                    if let Some(s) = m.skin {
                        *self.out.at(t.node, "skin") = s.into();
                    }
                }
            }
            "Camera" => self.camera(t),
            "BasisCurves" | "NurbsCurves" | "HermiteCurves" | "NurbsPatch" | "Points" | "TetMesh" | "Volume"
            | "ParticleField" => {
                let what = "These curves, points and volumes are left out. Turn them into meshes before exporting";
                self.out.lose(what, &t.prim.name);
            }
            "SphereLight" | "DiskLight" | "RectLight" | "CylinderLight" | "DistantLight" | "DomeLight"
            | "DomeLight_1" | "GeometryLight" | "PortalLight" => self.lamp(t),
            _ => {
                if let Some(s) = shape(t.prim) {
                    let look = self.binding(&t.path).and_then(|l| self.look(&l, &["st".into()], false).own);
                    let m = self.out.shape(&t.prim.name, &s, look);
                    *self.out.at(t.node, "mesh") = m.into();
                }
            }
        }
        Ok(())
    }
    fn camera(&mut self, t: &Thing) {
        if t.prim.text("projection") == Some("orthographic") {
            self.out.lose("These cameras have no perspective and are left out", &t.prim.name);
            return;
        }
        // Höhe des Films und Brennweite in derselben Einheit
        let get = |n: &str, or: f64| t.prim.num(n).filter(|x| *x > 0.0).unwrap_or(or);
        let half = (get("verticalAperture", 15.2908) / (2.0 * get("focalLength", 50.0))).atan();
        self.out.camera(t.node, 2.0 * half.to_degrees() as f32);
    }
    /// Pfad des Materials an einem Ding, auch wenn es weiter oben steht
    pub fn binding(&self, path: &str) -> Option<String> {
        self.above(path).find_map(|(_, p)| bound(p)).map(String::from)
    }
}
/// Material, das ein Ding selbst nennt
pub fn bound(p: &Prim) -> Option<&str> {
    ["material:binding", "material:binding:preview", "material:binding:full"].iter().find_map(|n| p.link(n))
}
/// Formen, die nur mit ihren Maßen in der Datei stehen
fn shape(p: &Prim) -> Option<shapes::Shape> {
    let get = |n: &str, or: f32| p.num(n).map_or(or, |x| x.clamp(0.0, 1e6) as f32);
    let (r, h) = (get("radius", if p.kind == "Capsule" { 0.5 } else { 1.0 }), get("height", 2.0));
    let mut s = match p.kind.as_str() {
        "Cube" => return Some(shapes::cube(Vec3::splat(get("size", 2.0)))),
        "Sphere" => shapes::ball(r, 2.0 * r),
        "Cylinder" => shapes::tube(r, r, h),
        "Cylinder_1" => shapes::tube(get("radiusTop", 1.0), get("radiusBottom", 1.0), h),
        "Cone" => shapes::tube(0.0, r, h),
        "Capsule" => shapes::capsule(r, get("height", 1.0) + 2.0 * r),
        "Plane" => shapes::plane(Vec2::new(get("width", 2.0), get("length", 2.0))),
        _ => return None,
    };
    // Gebaut sind sie um y, hier stehen sie ohne Angabe um z
    let turn = match p.text("axis") {
        Some("Y") => return Some(s),
        Some("X") => Quat::from_rotation_z(-FRAC_PI_2),
        _ => Quat::from_rotation_x(FRAC_PI_2),
    };
    s.pos.iter_mut().chain(&mut s.nor).for_each(|v| *v = turn * *v);
    Some(s)
}

//! Was Projekte anderer Engines gemeinsam haben: viele Dateien, die aufeinander zeigen. Alles kommt in ein einziges
//! [`Doc`]. Was fehlt oder nicht mitkommt, wird gesammelt und am Ende in wenigen Sätzen gesagt.
mod body;
pub mod shapes;

use crate::gltf::{Doc, Taken, index};
use glam::{Mat4, Vec3};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    hash::{DefaultHasher, Hash, Hasher},
    path::{Component, Path, PathBuf},
    rc::Rc,
};

/// So viele Dinge dürfen in einer Szene stehen
pub const MOST: usize = 200_000;
/// Bilder, die der Import liest
const PICTURES: [&str; 8] = ["png", "jpg", "jpeg", "tga", "webp", "bmp", "dds", "ktx2"];
/// So viele Beispiele nennt ein Satz
const SHOWN: usize = 6;

/// Ein Modell aus dem Projekt
pub struct Model {
    pub doc: Doc,
    pub taken: Taken,
}
/// Alles, was schon da ist
pub struct Stage {
    pub doc: Doc,
    models: HashMap<PathBuf, Option<Rc<Model>>>,
    pictures: HashMap<PathBuf, Option<usize>>,
    /// Bild → Textur
    textures: HashMap<usize, usize>,
    dressed: HashMap<(usize, Vec<Option<usize>>), usize>,
    /// Prüfsumme einer Form und Material → Netz
    shapes: HashMap<(u64, Option<usize>), usize>,
    /// Was nicht mitkommt → wo
    lost: BTreeMap<String, BTreeSet<String>>,
}

impl Stage {
    pub fn new() -> Self {
        Self {
            doc: Doc::fresh(),
            models: HashMap::new(),
            pictures: HashMap::new(),
            textures: HashMap::new(),
            dressed: HashMap::new(),
            shapes: HashMap::new(),
            lost: BTreeMap::new(),
        }
    }
    /// Etwas kommt nicht mit. `what` ist ein ganzer Satz, `at` ein Beispiel dafür
    pub fn lose(&mut self, what: impl Into<String>, at: impl Into<String>) {
        self.lost.entry(what.into()).or_default().insert(at.into());
    }
    /// Ein Modell in einem der gewöhnlichen Formate, nur einmal gelesen
    pub fn model(&mut self, p: &Path) -> Option<Rc<Model>> {
        if let Some(m) = self.models.get(p) {
            return m.clone();
        }
        let new = match crate::open_model(p) {
            Ok(doc) => {
                let taken = self.doc.take(&doc);
                Some(Rc::new(Model { doc, taken }))
            }
            Err(e) => {
                self.lose("These models cannot be read and are left out", format!("{} ({e:#})", short(p)));
                None
            }
        };
        self.models.insert(p.into(), new.clone());
        new
    }
    /// Ein Modell hinstellen. Zurück kommen seine obersten Knoten
    pub fn stand(&mut self, m: &Model) -> Vec<usize> {
        self.doc.stand(&m.doc, &m.taken, true)
    }
    /// Ein Netz mit anderen Materialien, für dieselben nur einmal
    pub fn dress(&mut self, mesh: usize, look: Vec<Option<usize>>) -> usize {
        if look.iter().all(Option::is_none) {
            return mesh;
        }
        let doc = &mut self.doc;
        *self.dressed.entry((mesh, look)).or_insert_with_key(|(m, l)| doc.dress(*m, l))
    }
    /// Nummer eines Bilds in `images`. `None`: Es fehlt, oder niemand hier kann es lesen
    pub fn picture(&mut self, p: &Path) -> Option<usize> {
        if let Some(i) = self.pictures.get(p) {
            return *i;
        }
        let end = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let new = if !p.is_file() {
            self.lose("These pictures are missing", short(p));
            None
        } else if !PICTURES.contains(&end.as_str()) {
            self.lose("These pictures have a format the import cannot read. Save them as PNG", short(p));
            None
        } else if let Err(e) = seen(p, &end) {
            self.lose("These pictures cannot be read and are left out", format!("{} ({e:#})", short(p)));
            None
        } else {
            Some(self.doc.add_picture(p))
        };
        self.pictures.insert(p.into(), new);
        new
    }
    /// Ein Bild als Textur
    pub fn texture(&mut self, image: usize) -> usize {
        let doc = &mut self.doc;
        *self.textures.entry(image).or_insert_with(|| doc.add("textures", json!({"source": image})))
    }
    /// Ein Knoten mehr. `at`: Lage zum Elternknoten
    pub fn node(&mut self, name: &str, at: Mat4) -> usize {
        let n = self.doc.add("nodes", json!({"name": name, "children": []}));
        self.place(n, at);
        n
    }
    /// Lage eines Knotens zu seinem Elternknoten. Als Matrix nur, wenn es anders nicht zu sagen ist
    pub fn place(&mut self, node: usize, at: Mat4) {
        let at = if at.is_finite() { at } else { Mat4::IDENTITY };
        let (s, r, t) = at.to_scale_rotation_translation();
        let n = self.whole(node);
        let long = at.x_axis.length().max(at.y_axis.length()).max(at.z_axis.length()).max(1e-6);
        if r.is_finite() && Mat4::from_scale_rotation_translation(s, r, t).abs_diff_eq(at, 1e-4 * long) {
            (n["scale"], n["rotation"]) = (json!(s.to_array()), json!(r.normalize().to_array()));
            (n["translation"], n["matrix"]) = (json!(t.to_array()), Value::Null);
        } else {
            n["matrix"] = json!(at.to_cols_array());
        }
    }
    pub fn hang(&mut self, child: usize, parent: usize) {
        let c = self.at(parent, "children");
        match c.as_array_mut() {
            Some(c) => c.push(child.into()),
            None => *c = json!([child]),
        }
    }
    /// Ein Knoten. Aus einer kaputten Datei kann dort auch etwas anderes stehen
    fn whole(&mut self, node: usize) -> &mut Value {
        let n = &mut self.doc.j["nodes"][node];
        if !n.is_object() {
            *n = json!({});
        }
        n
    }
    /// Eine Angabe eines Knotens
    pub fn at(&mut self, node: usize, key: &str) -> &mut Value {
        &mut self.whole(node)[key]
    }
    pub fn extend(&mut self, node: usize, key: &str, v: Value) {
        let e = self.at(node, "extensions");
        if !e.is_object() {
            *e = json!({});
        }
        e[key] = v;
    }
    pub fn show(&mut self, node: usize, yes: bool) {
        self.extend(node, "KHR_node_visibility", json!({"visible": yes}));
    }
    pub fn lamp(&mut self, node: usize, lamp: Value) {
        let i = self.doc.add_lamp(lamp);
        self.extend(node, "KHR_lights_punctual", json!({"light": i}));
    }
    /// `fov`: senkrechter Blickwinkel in Grad
    pub fn camera(&mut self, node: usize, fov: f32) {
        let own = json!({"type": "perspective", "perspective": {"yfov": fov.clamp(1.0, 170.0).to_radians()}});
        let i = self.doc.add("cameras", own);
        *self.at(node, "camera") = i.into();
    }
    /// Eine einfache Form als Netz, für gleiche nur einmal
    pub fn shape(&mut self, name: &str, s: &shapes::Shape, look: Option<usize>) -> usize {
        let mut h = DefaultHasher::new();
        s.pos.iter().chain(&s.nor).for_each(|p| p.to_array().map(f32::to_bits).hash(&mut h));
        s.idx.hash(&mut h);
        let key = (h.finish(), look);
        if let Some(m) = self.shapes.get(&key) {
            return *m;
        }
        let flat = |v: &[Vec3]| v.iter().flat_map(|p| p.to_array()).collect::<Vec<f32>>();
        let pos = self.doc.add_floats(3, &flat(&s.pos));
        let nor = self.doc.add_floats(3, &flat(&s.nor));
        let uv = self.doc.add_floats(2, &s.uv.iter().flat_map(|p| p.to_array()).collect::<Vec<f32>>());
        let idx = self.doc.add_numbers(1, &s.idx);
        let mut p = json!({"attributes": {"POSITION": pos, "NORMAL": nor, "TEXCOORD_0": uv}, "indices": idx});
        if let Some(l) = look {
            p["material"] = l.into();
        }
        let m = self.doc.add("meshes", json!({"name": name, "primitives": [p]}));
        self.shapes.insert(key, m);
        m
    }
    /// Nummern der Kinder eines Knotens
    pub fn below(&self, node: usize) -> Vec<usize> {
        self.doc.children(node)
    }
    /// Alles, was wegblieb, in ganzen Sätzen
    pub fn missing(&self) -> Vec<String> {
        let say = |(what, at): (&String, &BTreeSet<String>)| {
            let some = at.iter().take(SHOWN).cloned().collect::<Vec<_>>().join(", ");
            match at.len().saturating_sub(SHOWN) {
                0 => format!("{what}: {some}"),
                more => format!("{what}: {some} and {more} more"),
            }
        };
        self.lost.iter().map(say).collect()
    }
    /// Fertig: `root` ist der oberste Knoten
    pub fn done(mut self, name: &str, root: usize) -> anyhow::Result<Doc> {
        self.doc.j["scenes"] = json!([{"name": name, "nodes": [root]}]);
        self.doc.notes.extend(self.missing());
        self.doc.guard()?;
        Ok(self.doc)
    }
}
/// Ist es ein Bild mit einer Größe, die geht? Nur der Anfang wird gelesen, wo das reicht
fn seen(p: &Path, end: &str) -> anyhow::Result<()> {
    if end == "dds" || end == "ktx2" {
        return crate::picture::read(&crate::load(p)?, end).map(drop);
    }
    if p.metadata()?.len() < 300 {
        crate::load(p)?;
    }
    let (w, h) = image::ImageReader::open(p)?.with_guessed_format()?.into_dimensions()?;
    anyhow::ensure!((1..=16384).contains(&w) && (1..=16384).contains(&h), "it has {w} x {h} pixels");
    Ok(())
}
pub fn stem(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}
pub fn short(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
/// Ein Weg im Projekt. Was daraus hinausführt, gibt es nicht
pub fn inside(root: &Path, way: &str) -> Option<PathBuf> {
    let way = way.replace('\\', "/");
    let plain = |c: Component| matches!(c, Component::Normal(_) | Component::CurDir);
    let near = !way.is_empty() && !way.contains(':') && Path::new(&way).components().all(plain);
    near.then(|| root.join(way))
}
/// Farbe, wie man sie auf dem Bildschirm auswählt, als Lichtmenge
pub fn linear(c: f32) -> f32 {
    let c = c.max(0.0);
    if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_outside_the_project_is_read() {
        let r = Path::new("game");
        assert_eq!(inside(r, "art/wood.png"), Some(r.join("art/wood.png")));
        for bad in ["../wood.png", "/etc/passwd", "C:/x.png", "art/../../x", "\\\\host\\x", ""] {
            assert_eq!(inside(r, bad), None, "{bad}");
        }
        assert!((linear(1.0) - 1.0).abs() < 1e-6 && (linear(0.5) - 0.214).abs() < 1e-3);
    }
    #[test]
    fn what_is_missing_is_said_once() {
        let mut s = Stage::new();
        (0..9).for_each(|k| s.lose("Sounds are left out", format!("s{k}")));
        assert!(s.picture(Path::new("no/such.png")).is_none() && s.picture(Path::new("no/such.png")).is_none());
        let n = s.node("Root", Mat4::IDENTITY);
        let ball = s.shape("ball", &shapes::ball(0.5, 1.0), None);
        *s.at(n, "mesh") = ball.into();
        s.lamp(n, json!({"type": "point"}));
        s.camera(n, 60.0);
        let d = s.done("level", n).unwrap();
        let nodes = d.nodes();
        assert_eq!((d.lamps(&nodes).len(), d.cameras(&nodes)[0].fov.round(), nodes[0].mesh), (1, 60.0, Some(0)));
        assert_eq!(d.notes.len(), 2);
        assert!(d.notes.iter().any(|n| n == "Sounds are left out: s0, s1, s2, s3, s4, s5 and 3 more"));
    }
}

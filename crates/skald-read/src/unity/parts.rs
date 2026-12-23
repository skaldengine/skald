//! Ein Modell als Teil einer Szene. In Unity besteht es aus denselben Dingen wie alles andere, nur stehen sie in keiner
//! Datei. Hier entstehen sie aus den Knoten des Modells, mit den Nummern, die Unity ihnen gäbe.
use super::{Project, file::meta, ids::Meta, world::World, yaml::Thing};
use crate::{
    gltf::{index, local},
    project::{Model, inside, stem},
};
use glam::Mat4;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    f32::consts::FRAC_PI_2,
    path::Path,
    rc::Rc,
};

/// Klasse und Nummer für das Modell selbst. Beide gibt es in Unity nicht
pub const MODEL: u32 = u32::MAX;
const OWN: i64 = 1;

/// Ein Modell mit dem, was Unity darüber weiß
pub struct Known {
    pub model: Rc<Model>,
    pub meta: Meta,
    /// Oberste Knoten
    tops: Vec<usize>,
    /// Es gibt nur einen obersten, und Unity macht keinen eigenen darüber
    pub single: bool,
    /// Nummer in Unity → Netz und Material im Modell
    pub meshes: HashMap<i64, usize>,
    pub looks: HashMap<i64, usize>,
    /// Von den Achsen der Datei zu denen, in denen das Modell jetzt liegt
    pub axes: Mat4,
    /// Knoten, die eine Animation bewegt
    pub moving: HashSet<usize>,
}
impl Known {
    /// Knoten, an dessen Stelle in Unity der oberste steht
    pub fn root(&self) -> Option<usize> {
        self.tops.first().copied().filter(|_| self.single)
    }
    pub fn is_top(&self, node: usize) -> bool {
        self.tops.contains(&node)
    }
    /// Lage eines Knotens im Modell
    pub fn local(&self, node: usize) -> Mat4 {
        self.model.doc.list("nodes").get(node).map_or(Mat4::IDENTITY, local)
    }
}
fn name(v: &Value) -> &str {
    v["name"].as_str().unwrap_or_default()
}

impl Project {
    pub fn known(&mut self, way: &Path) -> Option<Rc<Known>> {
        if let Some(k) = self.models.get(way) {
            return k.clone();
        }
        let new = self.read(way).map(Rc::new);
        self.models.insert(way.into(), new.clone());
        new
    }
    fn read(&mut self, way: &Path) -> Option<Known> {
        let model = self.stage.model(way)?;
        let meta = Meta::read(&meta(way));
        let doc = &model.doc;
        let nodes = doc.list("nodes");
        let fbx = way.extension().is_some_and(|e| e.eq_ignore_ascii_case("fbx") || e.eq_ignore_ascii_case("obj"));
        let mut tops = doc.roots();
        // Darüber liegt in FBX immer noch einer ohne Namen
        if let ([one], true) = (&tops[..], fbx) {
            tops = doc.children(*one);
        }
        tops.retain(|t| *t < nodes.len());
        let mut meshes = HashMap::new();
        for n in nodes {
            if let Some(m) = index(&n["mesh"]) {
                meshes.entry(meta.named(43, name(n))).or_insert(m);
            }
        }
        for (i, m) in doc.list("meshes").iter().enumerate() {
            meshes.entry(meta.named(43, name(m))).or_insert(i);
        }
        let mut looks = HashMap::new();
        for (i, m) in doc.list("materials").iter().enumerate() {
            looks.entry(meta.named(21, name(m))).or_insert(i);
            // Ein Material des Projekts anstelle des eigenen: genannt, oder im Ordner daneben
            let given = meta.looks.get(name(m)).and_then(|g| self.guids.get(g)).cloned();
            let beside = || inside(&way.with_file_name("Materials"), &format!("{}.mat", name(m)));
            let file = given.or_else(|| beside().filter(|p| p.is_file()));
            if let Some(j) = file.and_then(|f| self.material(&f)) {
                self.stage.doc.j["materials"][model.taken.material(i)] = j;
            }
        }
        let up = doc.j["asset"]["extras"]["up"] == "z" && !meta.baked;
        let moving = doc.list("animations").iter().filter_map(|a| a["channels"].as_array()).flatten();
        Some(Known {
            single: tops.len() == 1 && !meta.whole,
            axes: if up { Mat4::from_rotation_x(-FRAC_PI_2) } else { Mat4::IDENTITY },
            moving: moving.filter_map(|c| index(&c["target"]["node"])).collect(),
            model,
            meta,
            tops,
            meshes,
            looks,
        })
    }
    /// Alles, woraus das Modell in Unity bestünde
    pub fn parts(&mut self, way: &Path) -> Option<World> {
        let k = self.known(way)?;
        let doc = &k.model.doc;
        let mut w = World::default();
        let j = json!({"way": way.to_string_lossy()});
        w.add(Thing { class: MODEL, id: OWN, hollow: false, j });
        let link = |id: i64| json!({"fileID": id.to_string()});
        // Knoten, sein Weg und sein Elternknoten. Ohne Knoten: der oberste, den Unity selbst macht
        let mut todo = vec![(k.root(), String::new(), 0)];
        let (mut seen, mut ways) = (HashSet::new(), HashMap::<String, usize>::new());
        while let Some((node, at, up)) = todo.pop() {
            if node.is_some_and(|n| !seen.insert(n)) || at.len() > 2000 {
                continue;
            }
            let own = node.map_or(&Value::Null, |n| &doc.list("nodes")[n]);
            let mut put = |class: u32, j: Value| {
                let ids = k.meta.at(class, &at, k.single);
                w.same.extend(ids[1..].iter().map(|i| (*i, ids[0])));
                w.add(Thing { class, id: ids[0], hollow: false, j });
                ids[0]
            };
            let part = json!({"model": link(OWN), "node": node});
            let called = if at.is_empty() { stem(way) } else { name(own).into() };
            let go = put(1, json!({"m_Name": called, "m_IsActive": "1"}));
            let t = put(4, json!({"m_GameObject": link(go), "m_Father": link(up), "part": part, "top": at.is_empty()}));
            if !own["mesh"].is_null() {
                let skin = put(137, json!({}));
                let r = put(23, json!({"m_GameObject": link(go), "part": part}));
                w.things.remove(&skin);
                w.same.insert(skin, r);
            }
            let below = node.map_or_else(|| k.tops.clone(), |n| doc.children(n));
            for c in below {
                let own = &doc.list("nodes")[c];
                // Lampen und Kameras hängen hier an einem eigenen Knoten, den es in Unity nicht gibt
                let n = name(own).replace('/', "_");
                let long = format!("{at}/{n}");
                let count = ways.entry(long.clone()).or_default();
                *count += 1;
                todo.push((Some(c), if *count > 1 { format!("{long} {}", *count - 1) } else { long }, t));
            }
        }
        Some(w)
    }
}

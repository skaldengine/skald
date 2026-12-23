//! Eine Datei in eine andere aufnehmen: Ein Spielprojekt besteht aus vielen Modellen, daraus wird hier eines. Alles
//! außer den Knoten kommt nur einmal dazu, gleich wie oft das Modell dasteht.
use super::{Doc, index};
use serde_json::{Value, json};

/// Um so viel verschieben sich die Nummern einer aufgenommenen Datei
#[derive(Clone, Copy, Debug)]
pub(crate) struct Taken {
    fields: usize,
    materials: usize,
    meshes: usize,
    cameras: usize,
    lamps: usize,
}
impl Taken {
    /// Nummer hier zu einem Netz der aufgenommenen Datei
    pub fn mesh(&self, i: usize) -> usize {
        self.meshes + i
    }
    pub fn material(&self, i: usize) -> usize {
        self.materials + i
    }
}
/// Bilder, die es statt des gewöhnlichen gibt
const OTHER: [&str; 3] = ["EXT_texture_webp", "MSFT_texture_dds", "KHR_texture_basisu"];
const LIGHTS: &str = "/extensions/KHR_lights_punctual/lights";

impl Doc {
    /// Alles aus `o` übernehmen außer dem, was in der Szene steht
    pub(crate) fn take(&mut self, o: &Doc) -> Taken {
        let n = |k: &str| self.list(k).len();
        let (views, images, textures) = (n("bufferViews"), n("images"), n("textures"));
        let lamps = self.j.pointer(LIGHTS).and_then(Value::as_array).map_or(0, Vec::len);
        let t = Taken {
            fields: n("accessors"),
            materials: n("materials"),
            meshes: n("meshes"),
            cameras: n("cameras"),
            lamps,
        };
        let (buffers, made, folders) = (self.buffers.len(), self.made.len(), self.folders.len());
        self.buffers.extend(o.buffers.iter().cloned());
        self.made.extend(o.made.iter().cloned());
        self.folders.extend(o.folders.iter().cloned());
        self.folders.push(o.dir.clone());
        self.notes.extend(o.notes.iter().cloned());
        for mut v in o.list("bufferViews").to_vec() {
            shift(v.get_mut("buffer"), buffers);
            self.add("bufferViews", v);
        }
        for mut v in o.list("accessors").to_vec() {
            for k in ["/bufferView", "/sparse/indices/bufferView", "/sparse/values/bufferView"] {
                shift(v.pointer_mut(k), views);
            }
            self.add("accessors", v);
        }
        for mut v in o.list("images").to_vec() {
            shift(v.get_mut("bufferView"), views);
            shift(v.get_mut("made"), made);
            each(&mut v, "mix").for_each(|m| shift(m.get_mut("image"), images));
            match index(&v["folder"]).filter(|k| *k < o.folders.len()) {
                Some(k) => v["folder"] = json!(k + folders),
                None if v["uri"].is_string() => v["folder"] = json!(self.folders.len() - 1),
                None => {}
            }
            self.add("images", v);
        }
        for mut v in o.list("textures").to_vec() {
            shift(v.get_mut("source"), images);
            OTHER.iter().for_each(|k| shift(v.pointer_mut(&format!("/extensions/{k}/source")), images));
            self.add("textures", v);
        }
        for mut v in o.list("materials").to_vec() {
            links(&mut v, textures);
            self.add("materials", v);
        }
        for mut v in o.list("meshes").to_vec() {
            for p in each(&mut v, "primitives") {
                shift(p.get_mut("indices"), t.fields);
                shift(p.get_mut("material"), t.materials);
                all(p.get_mut("attributes"), t.fields);
                each(p, "targets").for_each(|m| all(Some(m), t.fields));
                // Was dort gepackt war, ist schon ausgepackt
                if let Some(p) = p.as_object_mut() {
                    p.remove("extensions");
                }
            }
            self.add("meshes", v);
        }
        for v in o.list("cameras").to_vec() {
            self.add("cameras", v);
        }
        for v in o.j.pointer(LIGHTS).and_then(Value::as_array).into_iter().flatten() {
            self.add_lamp(v.clone());
        }
        t
    }
    /// Die Knoten aus `o` dazustellen, nachdem `take` den Rest geholt hat. `moves`: mit ihren Animationen. Zurück
    /// kommen die obersten. Sie hängen noch an nichts
    pub(crate) fn stand(&mut self, o: &Doc, t: &Taken, moves: bool) -> Vec<usize> {
        let (nodes, skins) = (self.list("nodes").len(), self.list("skins").len());
        for mut v in o.list("nodes").to_vec() {
            each(&mut v, "children").for_each(|c| shift(Some(c), nodes));
            each_at(&mut v, "/extensions/MSFT_lod/ids").for_each(|c| shift(Some(c), nodes));
            shift(v.get_mut("mesh"), t.meshes);
            shift(v.get_mut("skin"), skins);
            shift(v.get_mut("camera"), t.cameras);
            shift(v.pointer_mut("/extensions/KHR_lights_punctual/light"), t.lamps);
            all(v.pointer_mut("/extensions/EXT_mesh_gpu_instancing/attributes"), t.fields);
            self.add("nodes", v);
        }
        for mut v in o.list("skins").to_vec() {
            each(&mut v, "joints").for_each(|c| shift(Some(c), nodes));
            shift(v.get_mut("skeleton"), nodes);
            shift(v.get_mut("inverseBindMatrices"), t.fields);
            self.add("skins", v);
        }
        for mut v in o.list("animations").iter().filter(|_| moves).cloned() {
            for s in each(&mut v, "samplers") {
                shift(s.get_mut("input"), t.fields);
                shift(s.get_mut("output"), t.fields);
            }
            each(&mut v, "channels").for_each(|c| shift(c.pointer_mut("/target/node"), nodes));
            self.add("animations", v);
        }
        o.roots().into_iter().map(|r| r + nodes).collect()
    }
    /// Eine Lampe mehr. Zurück kommt ihre Nummer
    pub(crate) fn add_lamp(&mut self, v: Value) -> usize {
        if self.j.pointer(LIGHTS).is_none_or(|l| !l.is_array()) {
            self.j["extensions"] = json!({"KHR_lights_punctual": {"lights": []}});
        }
        let Some(l) = self.j.pointer_mut(LIGHTS).and_then(Value::as_array_mut) else { return 0 };
        l.push(v);
        l.len() - 1
    }
    /// Dasselbe Netz mit anderen Materialien. Wo `None` steht, bleibt seines
    pub(crate) fn dress(&mut self, mesh: usize, look: &[Option<usize>]) -> usize {
        let Some(mut m) = self.list("meshes").get(mesh).cloned() else { return mesh };
        for (p, l) in each(&mut m, "primitives").zip(look) {
            if let Some(l) = l {
                p["material"] = json!(l);
            }
        }
        self.add("meshes", m)
    }
}
fn shift(v: Option<&mut Value>, by: usize) {
    let Some(v) = v else { return };
    if let Some(i) = index(v) {
        *v = json!(i + by);
    }
}
/// Alle Zahlen eines Objekts
fn all(v: Option<&mut Value>, by: usize) {
    let v = v.and_then(Value::as_object_mut);
    v.into_iter().flat_map(|o| o.values_mut()).for_each(|x| shift(Some(x), by));
}
fn each<'a>(v: &'a mut Value, k: &str) -> impl Iterator<Item = &'a mut Value> + use<'a> {
    v.get_mut(k).and_then(Value::as_array_mut).into_iter().flatten()
}
fn each_at<'a>(v: &'a mut Value, at: &str) -> impl Iterator<Item = &'a mut Value> + use<'a> {
    v.pointer_mut(at).and_then(Value::as_array_mut).into_iter().flatten()
}
/// Verweise eines Materials auf Bilder, auch die in Erweiterungen: Sie stehen unter Namen wie `normalTexture`
fn links(v: &mut Value, by: usize) {
    for (k, x) in v.as_object_mut().into_iter().flatten() {
        if k.ends_with("Texture") {
            shift(x.get_mut("index"), by);
        } else {
            links(x, by);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gltf::place;
    use std::path::Path;
    /// Ein Dreieck mit Bild an einem Knoten unter einem anderen
    fn chair() -> Doc {
        let mut d = Doc::fresh();
        d.dir = "models".into();
        let p = d.add_floats(3, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        let i = d.add_numbers(1, &[0, 1, 2]);
        d.add("images", json!({"uri": "wood.png"}));
        d.add("textures", json!({"source": 0}));
        d.add(
            "materials",
            json!({"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}},
            "extensions": {"KHR_materials_clearcoat": {"clearcoatTexture": {"index": 0}}}}),
        );
        d.add("meshes", json!({"primitives": [{"attributes": {"POSITION": p}, "indices": i, "material": 0}]}));
        d.add("nodes", json!({"name": "Chair", "children": [1]}));
        d.add("nodes", json!({"name": "Seat", "mesh": 0, "translation": [0, 1, 0]}));
        d.add_lamp(json!({"type": "point"}));
        d
    }
    #[test]
    fn a_model_stands_in_another_file() {
        let (one, mut d) = (chair(), chair());
        let t = d.take(&one);
        let a = d.stand(&one, &t, true);
        let b = d.stand(&one, &t, true);
        assert_eq!((&a[..], &b[..]), (&[2][..], &[4][..]));
        d.j["scenes"] = json!([{"nodes": [0, a[0], b[0]]}]);
        let n = d.nodes();
        assert_eq!(n.iter().filter_map(|n| n.mesh).collect::<Vec<_>>(), [0, 1, 1], "the copies share a mesh");
        assert_eq!(place(&n[5].global).y, 1.0);
        let p = &d.list("meshes")[1]["primitives"][0];
        assert_eq!(d.vecs::<3>(index(&p["attributes"]["POSITION"]).unwrap()).unwrap()[1], [1.0, 0.0, 0.0]);
        assert_eq!(d.read(index(&p["indices"]).unwrap()).unwrap().1, [0.0, 1.0, 2.0]);
        let m = &d.list("materials")[1];
        assert_eq!(m["pbrMetallicRoughness"]["baseColorTexture"]["index"], 1);
        assert_eq!(m["extensions"]["KHR_materials_clearcoat"]["clearcoatTexture"]["index"], 1);
        assert_eq!((d.list("images")[1]["folder"].as_u64(), d.folders[0].as_path()), (Some(0), Path::new("models")));
        let own = d.dress(1, &[Some(0)]);
        assert_eq!((&d.list("meshes")[own]["primitives"][0]["material"], own), (&json!(0), 2));
    }
}

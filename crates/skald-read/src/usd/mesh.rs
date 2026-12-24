//! Netze: Vielecke in Dreiecke zerlegen, nach Material teilen und gleiche Ecken zusammenlegen.
use super::{
    Prim,
    cut::cut,
    field::{Field, Spot},
    nodes::{Build, Thing, bound},
    skin::Hold,
};
use crate::gltf::limits::SHAPES;
use anyhow::{Result, ensure};
use glam::Vec3;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Mehr UV-Sätze nimmt der Import nicht mit
const SETS: usize = 4;
/// Ecken aller Netze zusammen
const MOST: usize = 150_000_000;
/// Eine Ecke: Punkt, Normale, UV, Farbe. Gleich ist, was in allen Bits gleich ist
type Key = [u32; 4 + 2 * SETS + 4];
/// Woran man dasselbe Netz erkennt: wo seine Werte liegen, seine Materialien und seine Knochen
#[derive(PartialEq, Eq, Hash)]
pub struct Which {
    values: Vec<usize>,
    looks: Vec<Option<String>>,
    bones: Option<String>,
}
/// Nummern in der Ausgabe
#[derive(Clone, Copy)]
pub struct Made {
    pub mesh: usize,
    pub skin: Option<usize>,
}
/// Verschiebungen je Punkt des Netzes
struct Target {
    name: String,
    pos: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
}
/// Ein Netz, wie es in der Datei steht
struct Mesh<'a> {
    p: &'a Prim,
    points: Vec<[f32; 3]>,
    /// Punkt jeder Ecke
    ids: Vec<usize>,
    /// Anfang und Zahl der Ecken jeder Fläche
    faces: Vec<(usize, usize)>,
    /// Umlauf im Uhrzeigersinn
    left: bool,
}
fn bits(x: f32) -> u32 {
    // −0 und 0 sind dieselbe Ecke, und Unzahlen sollen nicht bis ins Spiel kommen
    if x.is_finite() && x != 0.0 { x.to_bits() } else { 0 }
}
/// Orte aller Werte, von denen das Netz abhängt
fn values(p: &Prim) -> Vec<usize> {
    let own = p.children.iter().filter(|c| c.kind == "GeomSubset").flat_map(|c| &c.props);
    let all = p.props.iter().chain(own).filter(|(n, _)| !n.starts_with("xformOp"));
    all.filter_map(|(_, a)| a.now()).map(|v| std::ptr::from_ref(v) as usize).collect()
}
impl<'a> Mesh<'a> {
    fn new(p: &'a Prim) -> Option<Self> {
        let points = p.value("points")?.rows::<3>();
        let ids = p.value("faceVertexIndices")?.ids();
        let mut at = 0usize;
        let face = |n: usize| {
            let from = at;
            at = at.saturating_add(n);
            (from, n)
        };
        let faces: Vec<(usize, usize)> = p.value("faceVertexCounts")?.ids().into_iter().map(face).collect();
        let left = p.text("orientation") == Some("leftHanded");
        // Eine Fläche, die über die Liste hinausgeht, gibt es nur in kaputten Dateien
        (!points.is_empty() && at <= ids.len()).then_some(Self { p, points, ids, faces, left })
    }
    fn size(&self) -> [usize; 3] {
        [self.faces.len(), self.points.len(), self.ids.len()]
    }
    /// Werte einer Eigenschaft, mit den Nummern, die neben ihr stehen
    fn field<const N: usize>(&self, name: &str) -> Option<Field<N>> {
        Field::new(self.p.props.get(name)?, self.p.props.get(&format!("{name}:indices")), self.size())
    }
    fn place(&self, point: usize) -> Vec3 {
        self.points.get(point).copied().unwrap_or_default().into()
    }
    /// UV-Sätze, der übliche zuerst
    fn uvs(&self) -> Vec<String> {
        let flat = |k: &str| k.starts_with("texCoord2") || k.starts_with("float2") || k.starts_with("half2");
        let all = self.p.props.iter().filter(|(_, a)| flat(&a.kind) && a.now().is_some());
        let mut all: Vec<String> = all.filter_map(|(n, _)| Some(n.strip_prefix("primvars:")?.to_string())).collect();
        all.sort_by_key(|n| (n != "st", n.to_lowercase().contains("light")));
        all.truncate(SETS);
        all
    }
    /// Dreiecke aus Stellen, nach Material getrennt. 0 ist das Material des Netzes, danach kommen die Teile
    fn triangles(&self, slots: &[usize]) -> BTreeMap<usize, Vec<Spot>> {
        let holes = self.p.value("holeIndices").map(|v| v.ids()).unwrap_or_default();
        let holes: HashSet<usize> = holes.into_iter().collect();
        let mut out: BTreeMap<usize, Vec<Spot>> = BTreeMap::new();
        for (f, (from, n)) in self.faces.iter().enumerate() {
            if *n < 3 || holes.contains(&f) {
                continue;
            }
            let ids = &self.ids[*from..from + n];
            if ids.iter().any(|i| *i >= self.points.len()) {
                continue;
            }
            let corners: Vec<Vec3> = ids.iter().map(|i| self.place(*i)).collect();
            let to = out.entry(slots.get(f).copied().unwrap_or(0)).or_default();
            for [a, b, c] in cut(&corners) {
                let way = if self.left { [a, c, b] } else { [a, b, c] };
                let spot = |k: usize| Spot { face: f as u32, point: ids[k] as u32, corner: (from + k) as u32 };
                to.extend(way.map(spot));
            }
        }
        out
    }
    /// Runde Normalen, wenn die Datei keine nennt: Jede Fläche zieht nach ihrer Größe
    fn round(&self, parts: &BTreeMap<usize, Vec<Spot>>) -> Vec<[f32; 3]> {
        let mut out = vec![Vec3::ZERO; self.points.len()];
        for t in parts.values().flat_map(|p| p.chunks_exact(3)) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|s| self.place(s.point as usize));
            let n = (b - a).cross(c - a);
            t.iter().for_each(|s| out[s.point as usize] += n);
        }
        out.iter().map(|n| n.normalize_or(Vec3::Y).to_array()).collect()
    }
}
impl<'a> Build<'a> {
    /// Ein Netz an einem Knoten. Steht dasselbe öfter da, entsteht es nur einmal
    pub fn mesh(&mut self, t: &Thing<'a>) -> Result<Option<Made>> {
        let own = self.binding(&t.path);
        let subs: Vec<&'a Prim> = t.prim.children.iter().filter(|c| c.kind == "GeomSubset").collect();
        // Teile gibt es auch für anderes als Materialien
        let subs: Vec<&Prim> = subs.into_iter().filter(|c| bound(c).is_some()).collect();
        let looks = [own.clone()].into_iter().chain(subs.iter().map(|s| bound(s).map(String::from))).collect();
        let hold = self.hold(t);
        let which = Which { values: values(t.prim), looks, bones: hold.as_ref().map(|h| h.path.clone()) };
        if let Some(m) = self.meshes.get(&which) {
            return Ok(*m);
        }
        let made = match Mesh::new(t.prim) {
            Some(m) => self.make(&m, &which.looks, &subs, hold.as_ref())?,
            None => {
                self.out.lose("These meshes have no surface or are damaged", &t.path);
                None
            }
        };
        self.meshes.insert(which, made);
        Ok(made)
    }
    fn make(&mut self, m: &Mesh, looks: &[Option<String>], subs: &[&Prim], h: Option<&Hold>) -> Result<Option<Made>> {
        self.corners += m.ids.len();
        ensure!(self.corners <= MOST, "its meshes have more than {MOST} corners. Split the file");
        let mut slots = vec![0; m.faces.len()];
        for (k, s) in subs.iter().enumerate() {
            for f in s.value("indices").map(|v| v.ids()).unwrap_or_default() {
                slots.get_mut(f).into_iter().for_each(|s| *s = k + 1);
            }
        }
        let parts = m.triangles(&slots);
        let smooth = m.p.text("subdivisionScheme") != Some("none");
        let normal = m.field::<3>("primvars:normals").or_else(|| m.field::<3>("normals"));
        let round = if normal.is_none() && smooth { m.round(&parts) } else { vec![] };
        if smooth && m.p.props.contains_key("subdivisionScheme") {
            self.note(
                "Objects with a smooth preview arrive with their coarse mesh. Apply the smoothing to get the fine one",
            );
        }
        let sets = m.uvs().into_iter().filter_map(|n| m.field::<2>(&format!("primvars:{n}")).map(|f| (n, f)));
        let (uvs, sets): (Vec<String>, Vec<Field<2>>) = sets.unzip();
        let both = m.p.num("doubleSided") == Some(1.0);
        let (shapes, mut out) = (self.shapes(m), vec![]);
        for (slot, spots) in &parts {
            let look = looks.get(*slot).cloned().flatten().map(|l| self.look(&l, &uvs, both));
            // Farben gelten, wenn das Material nach ihnen fragt oder wenn es keines gibt
            let tint = look.as_ref().map_or(Some("displayColor"), |l| l.tint.as_deref());
            let tint = tint.and_then(|n| m.field::<3>(&format!("primvars:{n}")));
            let alpha = m.field::<1>("primvars:displayOpacity").filter(|_| tint.is_some());
            let (mut seen, mut keys) = (HashMap::<Key, u32>::new(), Vec::<Key>::new());
            let corner = |s: &Spot| {
                let mut k: Key = [0; 4 + 2 * SETS + 4];
                k[0] = s.point;
                let n = normal.as_ref().map(|n| n.at(*s)).or(round.get(s.point as usize).copied());
                k[1..4].copy_from_slice(&n.unwrap_or_default().map(bits));
                for (i, u) in sets.iter().enumerate() {
                    // Hier zählt v von unten, in glTF von oben
                    let [x, y] = u.at(*s);
                    k[4 + 2 * i..6 + 2 * i].copy_from_slice(&[x, 1.0 - y].map(bits));
                }
                if let Some(c) = &tint {
                    let ([r, g, b], a) = (c.at(*s), alpha.as_ref().map_or(1.0, |a| a.at(*s)[0]));
                    k[4 + 2 * SETS..].copy_from_slice(&[r, g, b, a].map(bits));
                }
                *seen.entry(k).or_insert_with(|| {
                    keys.push(k);
                    keys.len() as u32 - 1
                })
            };
            let idx: Vec<u32> = spots.iter().map(corner).collect();
            let has = (normal.is_some() || !round.is_empty(), sets.len(), tint.is_some());
            let mut j = json!({"attributes": self.fields(m, &keys, has), "indices": self.out.doc.add_numbers(1, &idx)});
            if let Some(h) = h {
                self.weights(h, keys.iter().map(|k| k[0] as usize), &mut j["attributes"]);
            }
            if !shapes.is_empty() {
                j["targets"] = shapes.iter().map(|s| self.target(s, &keys)).collect::<Vec<Value>>().into();
            }
            if let Some(l) = look.and_then(|l| l.own) {
                j["material"] = l.into();
            }
            out.push(j);
        }
        if out.is_empty() {
            return Ok(None);
        }
        let names: Vec<&str> = shapes.iter().map(|s| s.name.as_str()).collect();
        let j = json!({"name": m.p.name, "primitives": out, "extras": {"targetNames": names}});
        let skin = h.map(|h| self.skin(h));
        Ok(Some(Made { mesh: self.out.doc.add("meshes", j), skin }))
    }
    /// Zahlenfelder der Ecken. `has`: Gibt es Normalen, wie viele UV-Sätze, gibt es Farben?
    fn fields(&mut self, m: &Mesh, keys: &[Key], has: (bool, usize, bool)) -> Value {
        let part = |from: usize, n: usize| -> Vec<f32> {
            keys.iter().flat_map(|k| k[from..from + n].iter().map(|b| f32::from_bits(*b))).collect()
        };
        let pos: Vec<f32> = keys.iter().flat_map(|k| m.place(k[0] as usize).to_array()).collect();
        let doc = &mut self.out.doc;
        let mut a = json!({"POSITION": doc.add_floats(3, &pos)});
        if has.0 {
            a["NORMAL"] = doc.add_floats(3, &part(1, 3)).into();
        }
        for s in 0..has.1 {
            a[format!("TEXCOORD_{s}")] = doc.add_floats(2, &part(4 + 2 * s, 2)).into();
        }
        if has.2 {
            a["COLOR_0"] = doc.add_floats(4, &part(4 + 2 * SETS, 4)).into();
        }
        a
    }
    /// Formziele des Netzes. Ihre Punkte stehen in eigenen Dingen
    fn shapes(&mut self, m: &Mesh) -> Vec<Target> {
        let names = m.p.value("skel:blendShapes").map_or(&[][..], |v| &v.texts);
        let links = m.p.props.get("skel:blendShapeTargets").map_or(&[][..], |a| &a.links);
        let mut out = vec![];
        for (k, l) in links.iter().enumerate().take(SHAPES) {
            let Some(s) = self.all.get(l).copied() else { continue };
            let at = s.value("pointIndices").map(|v| v.ids());
            let spread = |n: &str| -> Vec<[f32; 3]> {
                let some = s.value(n).map(|v| v.rows::<3>()).unwrap_or_default();
                let mut o = vec![[0.0; 3]; if some.is_empty() { 0 } else { m.points.len() }];
                for (i, d) in some.into_iter().enumerate() {
                    let to = at.as_ref().map_or(Some(i), |a| a.get(i).copied());
                    to.and_then(|i| o.get_mut(i)).into_iter().for_each(|o| *o = d);
                }
                o
            };
            if s.props.keys().any(|n| n.starts_with("inbetweens:")) {
                self.out.lose("These shapes have steps in between, only the last one is taken", &s.name);
            }
            let name = names.get(k).cloned().unwrap_or_else(|| s.name.clone());
            out.push(Target { name, pos: spread("offsets"), normal: spread("normalOffsets") });
        }
        if links.len() > SHAPES {
            self.note(format!("'{}' has more than {SHAPES} shapes, the rest is left out", m.p.name));
        }
        out
    }
    /// Ein Ziel für die Ecken eines Teils
    fn target(&mut self, t: &Target, keys: &[Key]) -> Value {
        let of = |v: &[[f32; 3]]| -> Vec<f32> {
            keys.iter().flat_map(|k| v.get(k[0] as usize).copied().unwrap_or_default()).collect()
        };
        let mut j = json!({"POSITION": self.out.doc.add_floats(3, &of(&t.pos))});
        if !t.normal.is_empty() {
            j["NORMAL"] = self.out.doc.add_floats(3, &of(&t.normal)).into();
        }
        j
    }
}

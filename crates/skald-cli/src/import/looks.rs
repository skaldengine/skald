//! Materialien der Datei benennen und je Farbton eines anlegen. Aus einer Datei können viele Modelle werden: Dasselbe
//! Material heißt in jedem gleich, und seine Bilder werden nur einmal gelesen.
use super::{
    convert::Import,
    material::{list, material},
    shade::Shade,
    slug,
    textures::Set,
    tones::palette,
};
use anyhow::Result;
use glam::Vec3;
use serde_json::Value;
use skald_asset::make::srgb;
use skald_read::gltf::{Doc, Node, index};
use std::collections::{BTreeSet, HashMap};

/// So viele Farbtöne aus Eckenfarben bekommt ein Material über alle Modelle hinweg
const TONES: usize = 64;

/// Ein übersetztes Material
struct Look {
    color: Vec3,
    /// TOML-Zeilen, `TINT` steht für den Farbton
    text: String,
    plants: bool,
    glows: bool,
    /// Farbton aus den Ecken und Name des Materials dafür
    tones: Vec<(Vec3, String)>,
}
#[derive(Default)]
pub struct Looks {
    names: HashMap<Option<usize>, String>,
    taken: BTreeSet<String>,
    done: HashMap<Option<usize>, Look>,
    sets: Vec<Set>,
    pub shade: Shade,
}
impl Looks {
    /// `name`: Name des Modells. Gibt es nur ein Material, heißt es genauso
    pub fn new(doc: &Doc, nodes: &[Node], name: &str) -> Self {
        let meshes: BTreeSet<usize> = nodes.iter().filter_map(|n| n.mesh).collect();
        let parts = meshes.iter().filter_map(|m| doc.list("meshes").get(*m)?["primitives"].as_array()).flatten();
        // Punkte und Linien kommen nicht mit
        let faces = parts.filter(|p| index(&p["mode"]).is_none_or(|m| m > 3));
        let all: BTreeSet<Option<usize>> = faces.map(|p| index(&p["material"])).collect();
        let mut l = Self::default();
        for m in &all {
            let src = source(doc, *m);
            let own = if all.len() == 1 { name.to_string() } else { own_name(name, src, *m) };
            l.names.insert(*m, free(own, &mut l.taken));
        }
        l
    }
    /// Gehört ein Name im Spiel schon zu etwas anderem, bekommt das Material eine Nummer. Sonst lägen seine Bilder auf
    /// fremden
    pub fn avoid(&mut self, foreign: impl Fn(&str) -> bool, notes: &mut BTreeSet<String>) {
        let mut all: Vec<Option<usize>> = self.names.keys().copied().collect();
        all.sort_unstable();
        for k in all.into_iter().filter(|k| foreign(&self.names[k])).collect::<Vec<_>>() {
            let was = self.names[&k].clone();
            let mut numbered = (2..).map(|i: usize| format!("{was}_{i}"));
            let Some(n) = numbered.find(|n| !self.taken.contains(n) && !foreign(n)) else { continue };
            notes.insert(format!("The game has another material or other textures called '{was}', this one is '{n}'"));
            self.taken.insert(n.clone());
            self.names.insert(k, n);
        }
    }
    /// Materialien für ein Modell. `tint`: je Dreieck Material der Datei und Farbton
    pub fn apply(&mut self, doc: &Doc, tint: &[(Option<usize>, Vec3)], i: &mut Import) -> Result<()> {
        i.sets = std::mem::take(&mut self.sets);
        let r = self.wear(doc, tint, i);
        // Auch wenn es nicht ging: Das nächste Modell braucht die Bilder vielleicht
        self.sets = i.sets.clone();
        r
    }
    fn wear(&mut self, doc: &Doc, tint: &[(Option<usize>, Vec3)], i: &mut Import) -> Result<()> {
        let order: BTreeSet<Option<usize>> = tint.iter().map(|t| t.0).collect();
        let mut to: HashMap<(Option<usize>, usize), u32> = HashMap::new();
        let mut pick = vec![0; tint.len()];
        for mat in &order {
            let mine: Vec<usize> = (0..tint.len()).filter(|k| tint[*k].0 == *mat).collect();
            let (colors, which) = palette(&mine.iter().map(|k| tint[*k].1).collect::<Vec<_>>());
            mine.iter().zip(which).for_each(|(k, w)| pick[*k] = w);
            self.look(doc, *mat, i)?;
            let look = self.done.get_mut(mat).expect("just made");
            for (k, c) in colors.iter().enumerate() {
                let n = look.tone(*c, &self.names[mat], &mut self.taken);
                let text = look.text.replace("TINT", &list(&(look.color * n.0).to_array()));
                if i.materials.iter().all(|m| m.0 != n.1) {
                    i.materials.push((n.1.clone(), text));
                }
                to.insert((*mat, k), i.mesh.material(&n.1));
            }
            if colors.len() > 1 {
                i.notes.insert(format!(
                    "The vertex colours of '{}' became {} materials with their own tint",
                    self.names[mat],
                    colors.len()
                ));
            }
        }
        i.mesh.tri_material = tint.iter().zip(&pick).map(|(t, p)| to[&(t.0, *p)]).collect();
        Ok(())
    }
    /// Beim ersten Mal übersetzen, danach nur noch sagen, was es ist
    fn look(&mut self, doc: &Doc, mat: Option<usize>, i: &mut Import) -> Result<()> {
        if !self.done.contains_key(&mat) {
            let own = self.names.entry(mat).or_insert_with(|| free("material".into(), &mut self.taken)).clone();
            let before = (std::mem::take(&mut i.plants), std::mem::take(&mut i.glows));
            let (color, text) = material(doc, source(doc, mat), &own, i)?;
            self.done.insert(mat, Look { color, text, plants: i.plants, glows: i.glows, tones: vec![] });
            (i.plants, i.glows) = before;
        }
        i.plants |= self.done[&mat].plants;
        i.glows |= self.done[&mat].glows;
        Ok(())
    }
}
impl Look {
    /// Farbton und Name zu einer Farbe. Was fast gleich aussieht, ist dasselbe Material
    fn tone(&mut self, c: Vec3, own: &str, taken: &mut BTreeSet<String>) -> (Vec3, String) {
        let eye = |c: Vec3| Vec3::from(c.to_array().map(srgb));
        let far = |t: &(Vec3, String)| eye(t.0).distance(eye(c));
        if let Some(t) = self.tones.iter().min_by(|a, b| far(a).total_cmp(&far(b)))
            && (far(t) < 0.02 || self.tones.len() >= TONES)
        {
            return t.clone();
        }
        let n = match self.tones.len() {
            0 => own.to_string(),
            k => free(format!("{own}_f{k}"), taken),
        };
        self.tones.push((c, n.clone()));
        (c, n)
    }
}
fn source(doc: &Doc, mat: Option<usize>) -> &Value {
    mat.and_then(|k| doc.list("materials").get(k)).unwrap_or(&Value::Null)
}
/// Name des Modells, dahinter der des Materials
fn own_name(name: &str, src: &Value, mat: Option<usize>) -> String {
    let own = slug(src["name"].as_str().unwrap_or(""));
    if own == name || own.starts_with(&format!("{name}_")) {
        own
    } else if own.is_empty() {
        format!("{name}_{}", mat.map_or("none".into(), |m| m.to_string()))
    } else {
        format!("{name}_{own}")
    }
}
/// Schon vergebene Namen bekommen eine Nummer
pub fn free(n: String, taken: &mut BTreeSet<String>) -> String {
    let numbered = |k: usize| if k == 1 { n.clone() } else { format!("{n}_{k}") };
    let r = (1..).map(numbered).find(|n| !taken.contains(n)).unwrap();
    taken.insert(r.clone());
    r
}

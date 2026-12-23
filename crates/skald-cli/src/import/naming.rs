//! Materialien der Datei benennen und je Farbton eines anlegen.
use super::{
    convert::Import,
    material::{list, material},
    slug,
    textures::Set,
    tones::palette,
};
use anyhow::Result;
use glam::Vec3;
use serde_json::Value;
use skald_read::gltf::Doc;
use std::collections::{BTreeSet, HashMap};

/// Vergebene Namen und Textursätze. Mit `--split` gelten sie für alle Gegenstände der Datei: Dasselbe Material heißt an
/// jedem gleich, und zwei verschiedene heißen nie gleich
#[derive(Default)]
pub struct Names {
    /// Es kommen mehrere Gegenstände: Wie das Modell zu heißen, sagt dann nicht mehr, welches Material gemeint ist
    many: bool,
    taken: BTreeSet<String>,
    /// Material der Datei → sein Name und seine Farbtöne: TOML-Zeilen und deren Name
    made: HashMap<Option<usize>, (String, Vec<(String, String)>)>,
    sets: Vec<Set>,
}
impl Names {
    /// Für `--split`
    pub fn of_all(doc: &Doc) -> Self {
        Self { many: doc.list("materials").len() > 1, ..Self::default() }
    }
}

/// Farbtöne je Material zusammenfassen. `tint`: je Dreieck Material der Datei und Farbton.
pub fn name_materials(
    doc: &Doc,
    name: &str,
    tint: &[(Option<usize>, Vec3)],
    names: &mut Names,
    i: &mut Import,
) -> Result<()> {
    let order: BTreeSet<Option<usize>> = tint.iter().map(|t| t.0).collect();
    i.sets = std::mem::take(&mut names.sets);
    let mut to: HashMap<(Option<usize>, usize), u32> = HashMap::new();
    let mut pick = vec![0; tint.len()];
    for mat in &order {
        let mine: Vec<usize> = (0..tint.len()).filter(|k| tint[*k].0 == *mat).collect();
        let (colors, which) = palette(&mine.iter().map(|k| tint[*k].1).collect::<Vec<_>>());
        mine.iter().zip(which).for_each(|(k, w)| pick[*k] = w);
        let src = mat.and_then(|k| doc.list("materials").get(k)).unwrap_or(&Value::Null);
        let (own, mut tones) = names.made.remove(mat).unwrap_or_else(|| {
            let alone = order.len() == 1 && !names.many;
            let own = if alone { name.to_string() } else { own_name(name, src, *mat) };
            (free(own, &mut names.taken), vec![])
        });
        let (color, text) = material(doc, src, &own, i)?;
        for (k, c) in colors.iter().enumerate() {
            let text = text.replace("TINT", &list(&(color * *c).to_array()));
            let n = tones.iter().find(|t| t.0 == text).map(|t| t.1.clone()).unwrap_or_else(|| {
                let k = tones.len();
                let n = if k == 0 { own.clone() } else { free(format!("{own}_f{k}"), &mut names.taken) };
                tones.push((text.clone(), n.clone()));
                n
            });
            if !i.materials.iter().any(|m| m.0 == n) {
                i.materials.push((n.clone(), text));
            }
            to.insert((*mat, k), i.mesh.material(&n));
        }
        if colors.len() > 1 {
            i.notes
                .insert(format!("The vertex colours of '{own}' became {} materials with their own tint", colors.len()));
        }
        names.made.insert(*mat, (own, tones));
    }
    names.sets = i.sets.clone();
    i.mesh.tri_material = tint.iter().zip(&pick).map(|(t, p)| to[&(t.0, *p)]).collect();
    Ok(())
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

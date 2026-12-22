//! Materialien der Datei benennen und je Farbton eines anlegen.
use super::{
    convert::Import,
    material::{list, material},
    slug,
    tones::palette,
};
use anyhow::Result;
use glam::Vec3;
use serde_json::Value;
use skald_asset::gltf::Doc;
use std::collections::{BTreeSet, HashMap};

/// Farbtöne je Material zusammenfassen. `tint`: je Dreieck Material der Datei und Farbton.
pub fn name_materials(doc: &Doc, name: &str, tint: &[(Option<usize>, Vec3)], i: &mut Import) -> Result<()> {
    let order: BTreeSet<Option<usize>> = tint.iter().map(|t| t.0).collect();
    let mut taken = BTreeSet::new();
    let mut to: HashMap<(Option<usize>, usize), u32> = HashMap::new();
    let mut pick = vec![0; tint.len()];
    for mat in &order {
        let mine: Vec<usize> = (0..tint.len()).filter(|k| tint[*k].0 == *mat).collect();
        let (colors, which) = palette(&mine.iter().map(|k| tint[*k].1).collect::<Vec<_>>());
        mine.iter().zip(which).for_each(|(k, w)| pick[*k] = w);
        let src = mat.and_then(|k| doc.list("materials").get(k)).unwrap_or(&Value::Null);
        let own = if order.len() == 1 { name.to_string() } else { own_name(name, src, *mat) };
        let own = free(own, &mut taken);
        let (color, text) = material(doc, src, &own, i)?;
        for (k, c) in colors.iter().enumerate() {
            let n = if k == 0 { own.clone() } else { free(format!("{own}_f{k}"), &mut taken) };
            i.materials.push((n.clone(), text.replace("TINT", &list(&(color * *c).to_array()))));
            to.insert((*mat, k), i.mesh.material(&n));
        }
        if colors.len() > 1 {
            i.notes
                .insert(format!("The vertex colours of '{own}' became {} materials with their own tint", colors.len()));
        }
    }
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
fn free(n: String, taken: &mut BTreeSet<String>) -> String {
    let numbered = |k: usize| if k == 1 { n.clone() } else { format!("{n}_{k}") };
    let r = (1..).map(numbered).find(|n| !taken.contains(n)).unwrap();
    taken.insert(r.clone());
    r
}

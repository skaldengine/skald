//! Ein Material der Datei in die TOML-Zeilen eines Skald-Materials übersetzen.
use super::{
    convert::Import,
    textures::{Set, shine},
};
use anyhow::Result;
use glam::Vec3;
use serde_json::Value;
use skald_asset::gltf::{Doc, float, floats, index};
use std::fmt::Write;

/// Texturverweise eines Materials: Farbe, Normale, Rauheit und Metall, Verdeckung, Leuchten
fn textures(m: &Value) -> [&Value; 5] {
    let p = &m["pbrMetallicRoughness"];
    let base = if p["baseColorTexture"].is_null() {
        &m["extensions"]["KHR_materials_pbrSpecularGlossiness"]["diffuseTexture"]
    } else {
        &p["baseColorTexture"]
    };
    [base, &m["normalTexture"], &p["metallicRoughnessTexture"], &m["occlusionTexture"], &m["emissiveTexture"]]
}
/// UV-Satz eines Verweises und seine Verschiebung, Drehung, Streckung
fn uv_of(t: &Value) -> (usize, [f32; 5]) {
    let x = &t["extensions"]["KHR_texture_transform"];
    let ([ox, oy], [sx, sy]) = (floats(&x["offset"], [0.0; 2]), floats(&x["scale"], [1.0; 2]));
    (index(&x["texCoord"]).or(index(&t["texCoord"])).unwrap_or(0), [ox, oy, float(&x["rotation"], 0.0), sx, sy])
}
/// Der UV-Satz, nach dem sich das ganze Material richtet: der seines ersten Bildes
pub fn uv_set(m: &Value) -> (usize, [f32; 5]) {
    textures(m).into_iter().find(|t| !t.is_null()).map_or((0, [0.0, 0.0, 0.0, 1.0, 1.0]), uv_of)
}
fn num(x: f32) -> String {
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').into()
}
pub fn list(v: &[f32]) -> String {
    format!("[{}]", v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))
}

/// Grundwerte aus Zahlen, ohne Bilder
struct Base {
    color: Vec3,
    rough: f32,
    metal: f32,
    glow: Vec3,
}
impl Base {
    fn read(src: &Value) -> Self {
        let (p, ext) = (&src["pbrMetallicRoughness"], &src["extensions"]);
        let old = &ext["KHR_materials_pbrSpecularGlossiness"];
        let old = (p.is_null() && !old.is_null()).then_some(old);
        let color = Vec3::from(floats::<3>(old.map_or(&p["baseColorFactor"], |o| &o["diffuseFactor"]), [1.0; 3]));
        let (rough, metal) = match old {
            Some(o) => (1.0 - float(&o["glossinessFactor"], 1.0), 0.0),
            // Ganz ohne Material wäre es laut glTF blankes Metall, gemeint ist das nie
            None if src.is_null() => (0.8, 0.0),
            None => (float(&p["roughnessFactor"], 1.0), float(&p["metallicFactor"], 1.0)),
        };
        let glow = Vec3::from(floats::<3>(&src["emissiveFactor"], [0.0; 3]))
            * float(&ext["KHR_materials_emissive_strength"]["emissiveStrength"], 1.0);
        Self { color, rough, metal, glow }
    }
}

/// Grundfarbe und TOML-Zeilen, `TINT` steht für den Farbton. Legt den Textursatz an, falls er neu ist.
pub fn material(doc: &Doc, src: &Value, name: &str, i: &mut Import) -> Result<(Vec3, String)> {
    let b = Base::read(src);
    let info = textures(src);
    let tex = pick(src, b.glow != Vec3::ZERO, name, i);
    let occlusion = if tex[3].is_some() { float(&info[3]["strength"], 1.0) } else { 1.0 };
    let leaf = cut(doc, src) && tex[0].is_some();
    let set = set(tex, occlusion, leaf, name, i);
    let mut t = format!(
        "a = {{ set = \"{set}\", size = 1, uv = true, tint = TINT, rough = {}, metal = {}, bump = {} }}\nwear = 0\n",
        num(b.rough),
        num(b.metal),
        num(float(&info[1]["scale"], 1.0))
    );
    if leaf {
        t += "cutout = true\nsss = 0.6\n";
    } else if src["doubleSided"].as_bool().unwrap_or(false) {
        t += "two_sided = true\n";
    }
    if b.glow != Vec3::ZERO {
        let c = tex[4].map(|x| anyhow::Ok(shine(&doc.image(x)?))).transpose()?.map_or(Vec3::ONE, |(c, _)| c);
        writeln!(t, "emissive = {}", list(&(b.glow * c).to_array()))?;
        if tex[4].is_some() {
            t += "glow_mask = 1\n";
        }
        i.notes.insert(format!("Material '{name}' only glows if its entity has `glow = 1` in the scene"));
    }
    note_losses(src, leaf, name, i);
    Ok((b.color, t))
}
/// Bilder, die sich denselben UV-Satz teilen. Andere kann Skald nicht mitnehmen.
fn pick(src: &Value, glows: bool, name: &str, i: &mut Import) -> [Option<usize>; 5] {
    let info = textures(src);
    let first = info.iter().find(|t| !t.is_null()).map(|t| uv_of(t));
    let mut tex = [None; 5];
    for (k, t) in info.iter().enumerate().filter(|(k, t)| !t.is_null() && (*k != 4 || glows)) {
        if Some(uv_of(t)) == first {
            tex[k] = index(&t["index"]);
        } else {
            i.notes.insert(format!(
                "Material '{name}': {} uses different UVs and is left out",
                ["colour", "normal", "roughness", "occlusion", "emission"][k]
            ));
        }
    }
    tex
}
/// Name eines passenden Textursatzes, notfalls ein neuer
fn set(tex: [Option<usize>; 5], occlusion: f32, cut: bool, name: &str, i: &mut Import) -> String {
    if let Some(s) = i.sets.iter().find(|s| s.tex == tex && s.occlusion == occlusion && s.cut == cut) {
        return s.name.clone();
    }
    // Einfarbiges teilt sich einen weißen Satz
    let n = if tex == [None; 5] { "plain_white" } else { name }.to_string();
    i.sets.push(Set { name: n.clone(), tex, occlusion, cut });
    n
}
/// Was Skald nicht darstellen kann
fn note_losses(src: &Value, leaf: bool, name: &str, i: &mut Import) {
    if let Some(a @ ("MASK" | "BLEND")) = src["alphaMode"].as_str().filter(|_| !leaf) {
        i.notes.insert(format!(
            "Material '{name}' is {}, Skald draws it opaque",
            if a == "MASK" { "cut out" } else { "transparent" }
        ));
    }
    let lost: Vec<&str> = src["extensions"].as_object().map_or(vec![], |o| {
        o.keys()
            .map(|k| k.trim_start_matches("KHR_materials_"))
            .filter(|k| !["emissive_strength", "pbrSpecularGlossiness", "ior", "specular", "unlit"].contains(k))
            .collect()
    });
    if !lost.is_empty() {
        i.notes.insert(format!("Material '{name}': {} is not supported by Skald", lost.join(", ")));
    }
}
/// Ausgeschnittene Form: das Material will Transparenz und sein Farbbild hat wirklich durchsichtige Stellen
pub fn cut(doc: &Doc, m: &Value) -> bool {
    matches!(m["alphaMode"].as_str(), Some("MASK" | "BLEND"))
        && index(&textures(m)[0]["index"])
            .and_then(|t| doc.image(t).ok())
            .is_some_and(|i| i.pixels().step_by(37).any(|p| p[3] < 60))
}

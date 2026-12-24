//! Ein Material der Datei in die TOML-Zeilen eines Skald-Materials übersetzen.
use super::{
    clear::{Clear, clear, mean},
    convert::Import,
    refs::{Pick, ROLES, lead, pick, textures},
    textures::{Set, shine},
};
use anyhow::Result;
use glam::Vec3;
use serde_json::Value;
use skald_read::gltf::{Doc, float, floats};
use std::fmt::Write;

pub fn num(x: f32) -> String {
    let s = format!("{x:.4}");
    s.trim_end_matches('0').trim_end_matches('.').into()
}
pub fn list(v: &[f32]) -> String {
    format!("[{}]", v.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))
}

/// Grundwerte aus Zahlen, ohne Bilder
pub struct Base {
    pub color: Vec3,
    pub alpha: f32,
    pub rough: f32,
    pub metal: f32,
    glow: Vec3,
}
impl Base {
    fn read(src: &Value) -> Self {
        let (p, ext) = (&src["pbrMetallicRoughness"], &src["extensions"]);
        let old = &ext["KHR_materials_pbrSpecularGlossiness"];
        let old = (p.is_null() && !old.is_null()).then_some(old);
        let [r, g, b, alpha] = floats(old.map_or(&p["baseColorFactor"], |o| &o["diffuseFactor"]), [1.0; 4]);
        let (rough, metal) = match old {
            Some(o) => (1.0 - float(&o["glossinessFactor"], 1.0), 0.0),
            // Ganz ohne Material wäre es laut glTF blankes Metall, gemeint ist das nie
            None if src.is_null() => (0.8, 0.0),
            // Gezeichnet statt beleuchtet: matt kommt dem am nächsten
            None if !ext["KHR_materials_unlit"].is_null() => (1.0, 0.0),
            None => (float(&p["roughnessFactor"], 1.0), float(&p["metallicFactor"], 1.0)),
        };
        let glow = Vec3::from(floats::<3>(&src["emissiveFactor"], [0.0; 3]))
            * float(&ext["KHR_materials_emissive_strength"]["emissiveStrength"], 1.0);
        Self { color: Vec3::new(r, g, b), alpha, rough, metal, glow }
    }
}

/// Grundfarbe und TOML-Zeilen, `TINT` steht für den Farbton. Legt den Textursatz an, falls er neu ist.
pub fn material(doc: &Doc, src: &Value, name: &str, i: &mut Import) -> Result<(Vec3, String)> {
    let b = Base::read(src);
    let clear = clear(doc, src, &b, name, i)?;
    let coat = coat(doc, src, &b)?.filter(|_| matches!(clear, Clear::Solid));
    let tex = picks(src, b.glow != Vec3::ZERO, name, i);
    // Glas und Lack sind von sich aus glatt. Ohne Bild brauchen sie keine Lage
    let bare = (matches!(clear, Clear::Glass(_)) || coat.is_some()) && tex[..3].iter().all(Option::is_none);
    let mut t = String::new();
    if !bare {
        let occlusion = if tex[3].is_some() { float(&textures(src)[3]["strength"], 1.0) } else { 1.0 };
        let cut = if let Clear::Cut(limit) = clear { Some(limit) } else { None };
        // Metall in einer Scheibe ist Blei, das nichts durchlässt. Ohne Bild wäre das alles
        let metal = if matches!(clear, Clear::Glass(_)) && tex[2].is_none() { 0.0 } else { b.metal };
        writeln!(
            t,
            "a = {{ set = \"{}\", size = 1, uv = true, tint = TINT, rough = {}, metal = {}, bump = {} }}",
            set(tex, occlusion, cut, name, i),
            num(b.rough),
            num(metal),
            num(float(&textures(src)[1]["scale"], 1.0))
        )?;
    }
    let color = if bare { "TINT" } else { "[1, 1, 1]" };
    let mut tint = b.color;
    match &clear {
        Clear::Solid => {}
        Clear::Cut(_) if b.metal < 0.3 => {
            i.plants = true;
            t += "cutout = true\nsss = 0.6\n";
        }
        Clear::Cut(_) => t += "cutout = true\n",
        Clear::Glass(g) if bare => {
            tint = g.color;
            writeln!(t, "glass = {{ color = TINT, {} }}", g.keys)?;
        }
        Clear::Glass(g) => writeln!(t, "glass = {{ color = {}, {} }}", list(&g.inner.to_array()), g.keys)?,
        Clear::Veil(k) => writeln!(t, "veil = {{ opacity = {} }}", num(*k))?,
    }
    if let Some(c) = &coat {
        writeln!(t, "paint = {{ color = {color}, {c} }}")?;
    }
    t += "wear = 0\n";
    if src["doubleSided"].as_bool() == Some(true) && matches!(clear, Clear::Solid) {
        t += "two_sided = true\n";
    }
    t += extras(src);
    if b.glow != Vec3::ZERO {
        glow(doc, b.glow, tex[4], &mut t, i)?;
    }
    note_losses(src, name, i);
    Ok((tint, t))
}
fn glow(doc: &Doc, glow: Vec3, tex: Option<Pick>, t: &mut String, i: &mut Import) -> Result<()> {
    let img = tex.and_then(|p| doc.image(p.tex).ok());
    let c = img.as_ref().map_or(Vec3::ONE, |i| shine(i).0);
    writeln!(t, "emissive = {}", list(&(glow * c).to_array()))?;
    if img.is_some() {
        *t += "glow_mask = 1\n";
    }
    i.glows = true;
    Ok(())
}
/// Klarlack (KHR_materials_clearcoat) als Schlüssel von `paint`, außer der Farbe
fn coat(doc: &Doc, src: &Value, b: &Base) -> Result<Option<String>> {
    let c = &src["extensions"]["KHR_materials_clearcoat"];
    if float(&c["clearcoatFactor"], 0.0) < 0.1 {
        return Ok(None);
    }
    let m = mean(doc, src)?;
    let one = |x: f32| num(x.clamp(0.0, 1.0));
    Ok(Some(format!(
        "metal = {}, rough = {}, flakes = 0, coat_rough = {}, peel = 0",
        one(b.metal * m.z),
        one(b.rough * m.y),
        one(float(&c["clearcoatRoughnessFactor"], 0.0).max(0.02))
    )))
}
/// Erweiterungen, für die es genau einen Schlüssel gibt
fn extras(src: &Value) -> &'static str {
    let sheen = floats::<3>(&src["extensions"]["KHR_materials_sheen"]["sheenColorFactor"], [0.0; 3]);
    if Vec3::from(sheen).max_element() > 0.05 { "cloth = true\n" } else { "" }
}
/// Bilder, die sich denselben UV-Satz teilen. Andere kann Skald nicht mitnehmen.
fn picks(src: &Value, glows: bool, name: &str, i: &mut Import) -> [Option<Pick>; 5] {
    let way = lead(src);
    let mut tex = [None; 5];
    for (k, t) in textures(src).into_iter().enumerate().filter(|(k, t)| !t.is_null() && (*k != 4 || glows)) {
        tex[k] = pick(t, &way);
        // Verdeckung rettet `shade.rs`
        if tex[k].is_none() && k != 3 {
            i.notes.insert(format!("Material '{name}': {} uses different UVs and is left out", ROLES[k]));
        }
    }
    tex
}
/// Name eines passenden Textursatzes, notfalls ein neuer
fn set(tex: [Option<Pick>; 5], occlusion: f32, cut: Option<f32>, name: &str, i: &mut Import) -> String {
    if let Some(s) = i.sets.iter().find(|s| s.tex == tex && s.occlusion == occlusion && s.cut == cut) {
        return s.name.clone();
    }
    // Einfarbiges teilt sich einen weißen Satz
    let n = if tex == [None; 5] { "plain_white" } else { name }.to_string();
    i.sets.push(Set { name: n.clone(), tex, occlusion, cut });
    n
}
/// Erweiterungen, aus denen etwas wird oder die auf das Bild kaum Einfluss haben
const USED: [&str; 12] = [
    "emissive_strength",
    "pbrSpecularGlossiness",
    "ior",
    "specular",
    "unlit",
    "transmission",
    "volume",
    "dispersion",
    "clearcoat",
    "sheen",
    "volume_scatter",
    "VRMC_materials_mtoon",
];
/// Was Skald nicht darstellen kann
fn note_losses(src: &Value, name: &str, i: &mut Import) {
    let lost: Vec<&str> = src["extensions"].as_object().map_or(vec![], |o| {
        o.keys().map(|k| k.trim_start_matches("KHR_materials_")).filter(|k| !USED.contains(k)).collect()
    });
    if !lost.is_empty() {
        i.notes.insert(format!("Material '{name}': {} is not supported by Skald", lost.join(", ")));
    }
    if !src["extensions"]["KHR_materials_unlit"].is_null() {
        i.notes.insert("What is drawn without light in the file (unlit) is lit like everything else".into());
    }
    if !src["extensions"]["VRMC_materials_mtoon"].is_null() {
        i.notes.insert("The shades and outlines of MToon are left out, Skald lights the figure itself".into());
    }
}

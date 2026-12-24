//! Ausdrücke einer VRM-Datei: welche Formziele sie bewegen und wie stark. Beide Fassungen kommen gleich heraus.
use super::list;
use crate::import::morphs;
use serde_json::Value;
use skald_read::gltf::{Doc, float, index};
use std::collections::BTreeMap;

/// Formziel und wie stark, 0..1
pub type Shape = BTreeMap<String, f32>;

#[derive(Debug, Default)]
pub struct Mood {
    /// Festgelegte heißen wie in Fassung 1: `happy`, `aa`, `blinkLeft`. Eigene behalten ihren Namen
    pub name: String,
    pub shape: Shape,
    /// Laut Datei blinzelt die Figur dabei nicht
    pub shut: bool,
    /// Laut Datei ist der Mund dabei schon vergeben
    pub mouth: bool,
    /// Ändert auch Farben, das kommt nicht mit
    pub paints: bool,
}
/// Festgelegte Namen der Fassung 0 und wie sie heute heißen
const OLD: [(&str, &str); 17] = [
    ("joy", "happy"),
    ("angry", "angry"),
    ("sorrow", "sad"),
    ("fun", "relaxed"),
    ("neutral", "neutral"),
    ("a", "aa"),
    ("i", "ih"),
    ("u", "ou"),
    ("e", "ee"),
    ("o", "oh"),
    ("blink", "blink"),
    ("blink_l", "blinkLeft"),
    ("blink_r", "blinkRight"),
    ("lookup", "lookUp"),
    ("lookdown", "lookDown"),
    ("lookleft", "lookLeft"),
    ("lookright", "lookRight"),
];

pub fn read(d: &Doc) -> Vec<Mood> {
    let x = &d.j["extensions"];
    let old = list(&x["VRM"]["blendShapeMaster"]["blendShapeGroups"]).map(|g| first(d, g));
    let new = &x["VRMC_vrm"]["expressions"];
    let new = ["preset", "custom"].iter().filter_map(|k| new[*k].as_object()).flatten().take(super::MOST);
    old.chain(new.map(|(n, e)| second(d, n, e))).filter(|m| !m.name.is_empty()).collect()
}
/// Name des Formziels `k` im Netz `mesh`, falls es beides gibt
fn target(d: &Doc, mesh: usize, k: usize) -> Option<String> {
    let m = d.list("meshes").get(mesh)?;
    let most = m["primitives"].as_array()?.iter().filter_map(|p| p["targets"].as_array()).map(Vec::len).max()?;
    (k < most).then(|| morphs::name(m, k))
}
/// Teile mit demselben Formziel sind in Skald eines, stärker als das stärkste wird es davon nicht
fn add(s: &mut Shape, name: Option<String>, weight: f32) {
    if let Some(n) = name.filter(|_| weight > 0.005) {
        let v = s.entry(n).or_default();
        *v = v.max(weight.min(1.0));
    }
}
fn first(d: &Doc, g: &Value) -> Mood {
    let (own, preset) = (g["name"].as_str().unwrap_or_default().trim(), g["presetName"].as_str().unwrap_or_default());
    let known = |n: &str| OLD.iter().find(|o| o.0.eq_ignore_ascii_case(n)).map(|o| o.1.to_string());
    let mut shape = Shape::new();
    for b in list(&g["binds"]) {
        let name = index(&b["mesh"]).zip(index(&b["index"])).and_then(|(m, k)| target(d, m, k));
        add(&mut shape, name, float(&b["weight"], 0.0) / 100.0);
    }
    let paints = list(&g["materialValues"]).next().is_some();
    // „Überrascht“ kannte die alte Fassung nicht, viele Figuren haben es trotzdem
    let own = if own.eq_ignore_ascii_case("surprised") { "surprised" } else { own };
    Mood { name: known(preset).unwrap_or_else(|| own.into()), shape, paints, ..Default::default() }
}
fn second(d: &Doc, name: &str, e: &Value) -> Mood {
    let mut shape = Shape::new();
    for b in list(&e["morphTargetBinds"]) {
        let mesh = index(&b["node"]).and_then(|n| index(&d.list("nodes").get(n)?["mesh"]));
        add(&mut shape, mesh.zip(index(&b["index"])).and_then(|(m, k)| target(d, m, k)), float(&b["weight"], 0.0));
    }
    let over = |k: &str| matches!(e[k].as_str(), Some("block" | "blend"));
    let paints = ["materialColorBinds", "textureTransformBinds"].iter().any(|k| list(&e[*k]).next().is_some());
    Mood { name: name.trim().into(), shape, shut: over("overrideBlink"), mouth: over("overrideMouth"), paints }
}

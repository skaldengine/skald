//! Wozu die Gegenstände der Datei da sind: Manche sieht man, manche sind nur grobe Fassungen für die Ferne oder
//! Körper zum Dagegenstoßen. Das sagen ihre Namen, so wie es Unreal, Unity, Godot und Blender halten.
use serde_json::Value;
use skald_read::gltf::{Doc, Node, index};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Shown,
    /// Man sieht es und stößt dagegen
    Both,
    /// Nur zum Dagegenstoßen
    Solid,
    /// Grobe Fassung von etwas, das es auch fein gibt
    Coarse,
}
impl Role {
    pub fn seen(self) -> bool {
        matches!(self, Self::Shown | Self::Both)
    }
    pub fn solid(self) -> bool {
        matches!(self, Self::Solid | Self::Both)
    }
}

/// Eine Rolle je Knoten. Kinder grober und unsichtbarer Knoten sind es auch
pub fn roles(doc: &Doc, nodes: &[Node]) -> Vec<Role> {
    let names: Vec<String> = nodes.iter().map(|n| label(doc, n)).collect();
    let steps: Vec<Option<(Family, u32)>> = names.iter().zip(nodes).map(|(s, n)| step(s, n.parent)).collect();
    let mut finest: HashMap<&Family, u32> = HashMap::new();
    for (f, k) in steps.iter().flatten() {
        finest.entry(f).and_modify(|o| *o = (*o).min(*k)).or_insert(*k);
    }
    let far: HashSet<usize> = nodes
        .iter()
        .filter_map(|n| doc.list("nodes")[n.index]["extensions"]["MSFT_lod"]["ids"].as_array())
        .flatten()
        .filter_map(index)
        .collect();
    let mut out: Vec<Role> = vec![];
    for (k, n) in nodes.iter().enumerate() {
        let above = n.parent.map(|p| out[p]).filter(|r| matches!(r, Role::Coarse | Role::Solid));
        let coarse = far.contains(&n.index) || steps[k].as_ref().is_some_and(|(f, s)| finest[f] < *s);
        out.push(above.unwrap_or(if coarse { Role::Coarse } else { body(&names[k]) }));
    }
    // Eine Datei nur aus Körpern will jemand als Modell haben
    if !nodes.iter().zip(&out).any(|(n, r)| n.mesh.is_some() && r.seen()) {
        out.fill(Role::Shown);
    }
    out
}
/// Gegenstände, für die die Datei einen eigenen Körper hat: `UCX_Rock_01` gehört zu `Rock`, sonst zum Elternknoten
pub fn covered(doc: &Doc, nodes: &[Node], roles: &[Role]) -> HashSet<usize> {
    let (mut names, mut above) = (HashSet::new(), HashSet::new());
    for (n, _) in nodes.iter().zip(roles).filter(|(n, r)| n.mesh.is_some() && **r == Role::Solid) {
        let name = label(doc, n);
        let stem = BEGINS.iter().find_map(|s| name.strip_prefix(s)).unwrap_or(&name);
        let stem = ENDS.iter().find_map(|s| stem.strip_suffix(s)).unwrap_or(stem);
        let short = stem.rsplit_once('_').filter(|(_, k)| k.chars().all(|c| c.is_ascii_digit())).map(|s| s.0);
        names.extend([Some(stem), short].into_iter().flatten().map(String::from));
        above.extend(n.parent);
    }
    // Szenen aus anderen Engines sagen es dazu, denn dort haben Körper keine Namen, an denen man sie erkennt
    let said = |k: usize| doc.list("nodes")[nodes[k].index]["extras"]["skald_body"] == true;
    let named = |k: usize| names.contains(label(doc, &nodes[k]).trim_end_matches("_lod0"));
    let own = |k: &usize| above.contains(k) || said(*k) || named(*k);
    (0..nodes.len()).filter(own).collect()
}
/// Wie ein Knoten heißt, ohne angehängte Nummer. Namenlose heißen wie ihr Netz
pub fn label(doc: &Doc, n: &Node) -> String {
    let mesh = || n.mesh.and_then(|m| doc.list("meshes").get(m)).unwrap_or(&Value::Null)["name"].as_str();
    plain(if n.name.is_empty() { mesh().unwrap_or_default() } else { &n.name })
}
/// Kleingeschrieben und ohne die Nummer, die Blender anhängt: `Tree_LOD1.002`
fn plain(name: &str) -> String {
    let s = name.to_lowercase();
    match s.rsplit_once('.') {
        Some((a, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => a.into(),
        _ => s,
    }
}
/// Name ohne die Stufe. Heißt ein Knoten nur `LOD1`, gehört er zu seinem Elternknoten
type Family = (String, Option<usize>);
fn step(name: &str, parent: Option<usize>) -> Option<(Family, u32)> {
    let (stem, k) = name.rsplit_once("lod")?;
    let k = k.trim_start_matches(['_', ' ', '-']).parse().ok()?;
    let short = stem.trim_end_matches(['_', ' ', '-', '.']);
    match (short.is_empty(), short.len() < stem.len()) {
        (true, _) => Some(((String::new(), parent), k)),
        (_, true) => Some(((short.into(), None), k)),
        _ => None,
    }
}
const BEGINS: [&str; 4] = ["ucx_", "ubx_", "usp_", "ucp_"];
const ENDS: [&str; 6] = ["-colonly", "-convcolonly", "_collision", "-collision", "_collider", "-collider"];
fn body(name: &str) -> Role {
    if BEGINS.iter().any(|s| name.starts_with(s))
        || ENDS.iter().any(|s| name.ends_with(s))
        || ["collision", "collider"].contains(&name)
    {
        Role::Solid
    } else if name.ends_with("-col") || name.ends_with("-convcol") {
        Role::Both
    } else {
        Role::Shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn of(nodes: Value) -> Vec<Role> {
        let j = json!({"asset": {"version": "2.0"}, "meshes": [{"primitives": []}], "nodes": nodes});
        let d = Doc::parse(j.to_string().as_bytes(), std::path::Path::new(".")).unwrap();
        let nodes = d.nodes();
        let mut r: Vec<(usize, Role)> = nodes.iter().map(|n| n.index).zip(roles(&d, &nodes)).collect();
        r.sort_by_key(|r| r.0);
        r.into_iter().map(|r| r.1).collect()
    }
    #[test]
    fn coarse_versions_and_bodies_are_known_by_name() {
        use Role::*;
        let thing = |n: &str| json!({"name": n, "mesh": 0});
        let r = of(json!([
            thing("Rock_LOD0"),
            thing("Rock_LOD1"),
            thing("Rock_LOD2.001"),
            thing("UCX_Rock_01"),
            thing("Wall-col"),
            thing("Melod2"),
            thing("Bush_LOD1"),
            {"name": "House", "children": [8, 9]},
            {"name": "LOD0", "mesh": 0},
            {"name": "LOD1", "children": [10]},
            thing("roof")
        ]));
        assert_eq!(r, [Shown, Coarse, Coarse, Solid, Both, Shown, Shown, Shown, Shown, Coarse, Coarse]);
        assert_eq!(of(json!([thing("UCX_Rock")])), [Shown], "nothing would be left");
    }
    #[test]
    fn a_body_belongs_to_a_thing() {
        let j = json!({"asset": {"version": "2.0"}, "meshes": [{"primitives": []}], "nodes": [
            {"name": "Rock.003", "mesh": 0}, {"name": "UCX_Rock_01", "mesh": 0}, {"name": "Tree", "mesh": 0},
            {"name": "Wall", "mesh": 0, "children": [4]}, {"name": "Shape-colonly", "mesh": 0}]});
        let d = Doc::parse(j.to_string().as_bytes(), std::path::Path::new(".")).unwrap();
        let nodes = d.nodes();
        let r = roles(&d, &nodes);
        let mut own = Vec::from_iter(covered(&d, &nodes, &r));
        own.sort();
        assert_eq!(own, [0, 3]);
    }
}

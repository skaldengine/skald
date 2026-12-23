//! Größe und Lage richten, wenn die Datei sie falsch oder gar nicht angibt. Sicher ist das bei Menschen, denn die sind
//! alle etwa gleich groß und stehen, und bei OBJ, das keine Einheit kennt.
use super::{Opts, skeleton::Joint};
use glam::{Mat4, Vec3};
use serde_json::Value;
use skald_read::gltf::{Doc, Node, index};
use std::collections::BTreeSet;

/// Zentimeter, Millimeter, Zoll, Fuß und das Gegenteil von Zentimetern
const UNITS: [f32; 5] = [0.01, 0.001, 0.0254, 0.3048, 100.0];

/// Alles so drehen, dass oben ist, was in der Datei entlang z liegt. `up`: 1 für z, −1 für −z
pub fn upright(nodes: &mut [Node], up: f32) {
    let m = Mat4::from_rotation_x((-90.0 * up).to_radians());
    nodes.iter_mut().for_each(|n| n.global = m * n.global);
}
/// Liegt ein Mensch entlang z? Dann war dort oben. Rückgabe: Vorzeichen
pub fn lying(j: &[Joint]) -> Option<f32> {
    let d = at(j, "head")? - at(j, "hips")?;
    (d.z.abs() > 2.0 * d.x.abs().max(d.y.abs())).then(|| d.z.signum())
}
fn at(j: &[Joint], name: &str) -> Option<Vec3> {
    j.iter().find(|j| j.name == name).map(|j| j.pos)
}
/// Maßstab und, falls es nicht 1 ist, warum. `human`: Gelenke, wenn es ein Mensch ist
pub fn scale(
    doc: &Doc,
    nodes: &[Node],
    o: &Opts,
    human: Option<&[Joint]>,
    notes: &mut BTreeSet<String>,
) -> (f32, String) {
    let keep = |s: f32, why: String| (s, format!("scaled by {s} because {why} (--scale 1 keeps it)"));
    if let Some(j) = human {
        let feet = at(j, "foot_l").zip(at(j, "foot_r")).map(|(a, b)| (a + b) * 0.5);
        let Some(tall) = at(j, "head").zip(feet).map(|(h, f)| h.distance(f) * 1.15) else {
            return (1.0, String::new());
        };
        if (0.3..5.0).contains(&tall) {
            return (1.0, String::new());
        }
        if let Some(s) = UNITS.into_iter().find(|s| (1.2..2.6).contains(&(tall * s))) {
            return keep(s, format!("the figure would be {tall:.3} m tall"));
        }
        notes.insert(format!("The figure is {tall:.3} m tall. If the unit is wrong, import again with --scale"));
        return (1.0, String::new());
    }
    if o.file.extension().is_none_or(|e| !e.eq_ignore_ascii_case("obj")) {
        return (1.0, String::new());
    }
    let (lo, hi) = bounds(doc, nodes);
    let size = hi - lo;
    // Etwas, das in y mitten durch den Boden geht und in z genau darauf steht, liegt wohl auf der Seite
    let half = |a: f32, b: f32| (a + b).abs() < 0.1 * (b - a);
    if o.up.is_none() && lo.z.abs() < 0.01 * size.z && half(lo.y, hi.y) && size.y > 0.0 {
        notes.insert("If it lies on its side, z is up in the file: import again with --up z".into());
    }
    let long = size.max_element();
    match long {
        l if !(50.0..1e6).contains(&l) => (1.0, String::new()),
        l if l < 3000.0 => keep(0.01, format!("it would be {l:.0} m large, and OBJ files know no unit")),
        l => keep(0.001, format!("it would be {l:.0} m large, and OBJ files know no unit")),
    }
}
/// Kleinste und größte Ecke der ganzen Datei
fn bounds(doc: &Doc, nodes: &[Node]) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for n in nodes {
        let mesh = n.mesh.and_then(|m| doc.list("meshes").get(m)).unwrap_or(&Value::Null);
        for part in mesh["primitives"].as_array().into_iter().flatten() {
            let Some(at) = index(&part["attributes"]["POSITION"]) else { continue };
            for p in doc.vecs::<3>(at).unwrap_or_default() {
                let p = n.global.transform_point3(p.into());
                if p.is_finite() {
                    (lo, hi) = (lo.min(p), hi.max(p));
                }
            }
        }
    }
    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::tests::opts;
    use serde_json::json;
    fn figure(k: f32, turned: bool) -> Vec<Joint> {
        let of = |name: &str, y: f32| {
            let pos = if turned { Vec3::Z * y * k } else { Vec3::Y * y * k };
            Joint { name: name.into(), parent: -1, pos }
        };
        vec![of("hips", 1.0), of("head", 1.6), of("foot_l", 0.1), of("foot_r", 0.1)]
    }
    #[test]
    fn people_are_as_tall_as_people() {
        let d = Doc::parse(br#"{"asset": {"version": "2.0"}}"#, std::path::Path::new(".")).unwrap();
        let mut notes = BTreeSet::new();
        for (k, s) in [(1.0, 1.0), (0.4, 1.0), (100.0, 0.01), (1000.0, 0.001), (39.37, 0.0254), (0.01, 100.0)] {
            assert_eq!(scale(&d, &[], &opts(), Some(&figure(k, false)), &mut notes).0, s, "{k}");
        }
        assert!(notes.is_empty());
        assert_eq!(
            (lying(&figure(1.0, false)), lying(&figure(1.0, true)), lying(&figure(-1.0, true))),
            (None, Some(1.0), Some(-1.0))
        );
    }
    #[test]
    fn upright_turns_the_front_along() {
        let j = json!({"asset": {"version": "2.0"}, "nodes": [{"translation": [1, 2, 3]}]});
        let d = Doc::parse(j.to_string().as_bytes(), std::path::Path::new(".")).unwrap();
        let mut n = d.nodes();
        upright(&mut n, 1.0);
        assert!(n[0].global.w_axis.truncate().distance(Vec3::new(1.0, 3.0, -2.0)) < 1e-5);
    }
}

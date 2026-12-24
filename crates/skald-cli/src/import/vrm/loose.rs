//! Federknochen einer VRM-Datei als Werte für `[spring]`.
use super::list;
use crate::import::swing::Loose;
use serde_json::Value;
use skald_read::gltf::{Doc, float, floats, index};

/// Zahlen einer Feder, in beiden Fassungen dieselben
struct Raw {
    stiff: f32,
    drag: f32,
    /// Schwerkraft, nach oben negativ
    fall: f32,
    /// Halbmesser um das Gelenk, Meter
    thick: f32,
}
impl Raw {
    /// `names`: wie Härte und Halbmesser in dieser Fassung heißen, `drag`: Bremsung ohne Angabe
    fn read(v: &Value, names: [&str; 2], drag: f32) -> Self {
        let dir = &v["gravityDir"];
        let [_, down, _] = match dir.is_object() {
            true => ["x", "y", "z"].map(|k| float(&dir[k], 0.0)),
            false => floats(dir, [0.0, -1.0, 0.0]),
        };
        Self {
            stiff: float(&v[names[0]], 1.0),
            drag: float(&v["dragForce"], drag),
            fall: float(&v["gravityPower"], 0.0) * -down,
            thick: float(&v[names[1]], 0.0),
        }
    }
    fn loose(&self, name: &str) -> Loose {
        Loose {
            name: name.into(),
            // Eine Härte von 1 ist dort das Übliche, 4 fast starr
            stiff: (self.stiff / (self.stiff.max(0.0) + 1.0)).clamp(0.05, 0.95),
            damping: (self.drag * 0.8).clamp(0.0, 1.0),
            // Ohne eigene Schwerkraft hängt es dort nie. Hier sieht das falsch aus, sobald sich der Körper neigt
            gravity: (self.fall.abs() > 0.01).then_some((1.0 + self.fall).clamp(0.0, 2.5)),
            thick: (self.thick > 0.001).then_some(self.thick.clamp(0.004, 0.1)),
        }
    }
}
/// Mittel über die Gelenke einer Kette. Das letzte sagt nur, wo sie endet
fn mean(joints: &[&Value]) -> Raw {
    let inner = &joints[..joints.len().saturating_sub(1).max(1).min(joints.len())];
    let all: Vec<Raw> = inner.iter().map(|j| Raw::read(j, ["stiffness", "hitRadius"], 0.5)).collect();
    let m = |f: fn(&Raw) -> f32| all.iter().map(f).sum::<f32>() / all.len().max(1) as f32;
    Raw { stiff: m(|r| r.stiff), drag: m(|r| r.drag), fall: m(|r| r.fall), thick: m(|r| r.thick) }
}
/// Was in der Datei als Federknochen steht: Nummer des Knotens und seine Werte
pub fn soft(d: &Doc) -> Vec<(usize, Loose)> {
    let x = &d.j["extensions"];
    let mut out = vec![];
    for g in list(&x["VRM"]["secondaryAnimation"]["boneGroups"]) {
        // Der Schreibfehler gehört zum Format
        let l = Raw::read(g, ["stiffiness", "hitRadius"], 0.4).loose(g["comment"].as_str().unwrap_or_default());
        out.extend(list(&g["bones"]).filter_map(index).map(|n| (n, l.clone())));
    }
    for s in list(&x["VRMC_springBone"]["springs"]) {
        let joints: Vec<&Value> = list(&s["joints"]).collect();
        let l = mean(&joints).loose(s["name"].as_str().unwrap_or_default());
        out.extend(joints.iter().filter_map(|j| index(&j["node"])).map(|n| (n, l.clone())));
    }
    out
}

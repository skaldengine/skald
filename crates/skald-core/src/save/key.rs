//! Woran ein Spielstand ein Ding wiedererkennt.
use crate::scene::EntityDesc;
use glam::Vec3;
use std::collections::{BTreeSet, HashMap};

/// Name, sonst Modell und Ort: bleibt gleich, wenn in der Szene etwas dazukommt
pub fn key(d: &EntityDesc) -> String {
    if !d.name.is_empty() {
        return d.name.clone();
    }
    let what = d.character.as_ref().unwrap_or(&d.model);
    key_at(what, d.pos)
}
pub fn key_at(what: &str, p: Vec3) -> String {
    format!("{what}@{:.2},{:.2},{:.2}", p.x, p.y, p.z)
}
/// Dinge aus Prefabs ohne eigenen Namen heißen alle gleich. Dann gehört ihr Ort zum Schlüssel, und stehen sie auch noch
/// an derselben Stelle, eine Zahl
pub fn tell_apart(born: &mut [(u32, String)], at: impl Fn(u32) -> Vec3) {
    let twice: Vec<bool> = {
        let mut n: HashMap<&str, u32> = HashMap::new();
        born.iter().for_each(|b| *n.entry(&b.1).or_default() += 1);
        born.iter().map(|b| n[&b.1[..]] > 1).collect()
    };
    let mut seen = BTreeSet::new();
    for ((id, key), _) in born.iter_mut().zip(twice).filter(|b| b.1) {
        let plain = key_at(key, at(*id));
        let mut n = 1;
        *key = plain.clone();
        while !seen.insert(key.clone()) {
            n += 1;
            *key = format!("{plain} {n}");
        }
    }
}

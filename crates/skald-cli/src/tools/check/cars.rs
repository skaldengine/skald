//! Autos, die fahren, aber niemand sieht: Vorlagen bringen kein Modell mit.
use skald_core::{assets::Assets, cars::Make, scene::SceneDesc};
use std::collections::BTreeMap;

pub fn hints(a: &Assets) -> Vec<String> {
    // Auto → erste Szene, in der es so steht
    let mut bare: BTreeMap<String, String> = BTreeMap::new();
    for s in a.list("scenes", "toml") {
        let Ok(d) = SceneDesc::load(a, &s) else { continue };
        for n in d.descs().filter(|e| e.model.is_empty()).filter_map(|e| e.car.clone()) {
            if Make::read(a, &n).is_ok_and(|m| m.desc.model.is_empty()) {
                bare.entry(n).or_insert_with(|| s.clone());
            }
        }
    }
    bare.into_iter()
        .map(|(n, s)| {
            format!(
                "Hint: the car '{n}' in scenes/{s}.toml has no model, so it drives but nobody sees it. \
                 Write model = \"name\" into cars/{n}.toml, and wheel = \"name\" under [front] and [rear]"
            )
        })
        .collect()
}

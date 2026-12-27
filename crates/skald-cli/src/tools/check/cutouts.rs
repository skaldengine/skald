use skald_core::{assets::Assets, files};
use std::collections::BTreeMap;

pub fn hints(a: &Assets) -> Vec<String> {
    let mut open: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, m) in a.materials().unwrap_or_default() {
        let set = m.a.set;
        if !m.cutout || m.shader.is_some() || set.is_empty() {
            continue;
        }
        let dir = a.cook.set_files(&set).0;
        let there = |part: &str| files::exists(dir.join(format!("{set}_{part}.png")));
        if there("base") && !there("alpha") {
            open.entry(set).or_default().push(format!("'{name}'"));
        }
    }
    let told = |(set, names): (String, Vec<String>)| {
        format!(
            "Hint: cutout = true in the material {} needs the picture textures/{set}_alpha.png, which is missing, so \
             leaves become full faces: save their shape there, white on black and as large as {set}_base.png",
            names.join(" and ")
        )
    };
    open.into_iter().map(told).collect()
}

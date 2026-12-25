use crate::{
    asset::{Asset, AssetKind},
    editor::Cx,
};
use skald_core::assets::Assets;
use skald_edit::{Item, Value};
use std::collections::{BTreeMap, HashSet};

/// Alle Dinge der Szene, in deren Text der Name vorkommt
pub fn uses(cx: &mut Cx, a: &Asset) -> Vec<Item> {
    let is = |v: &Value| v.as_str() == Some(&a.name);
    // Ein Material hängt auch an jedem Modell, das es mitbringt
    let made: HashSet<String> = match &cx.live {
        Some(l) if a.kind == AssetKind::Material => {
            let all = l.a.models.iter().filter(|m| m.1.materials.contains(&a.name));
            all.map(|m| m.0.clone()).collect()
        }
        _ => HashSet::new(),
    };
    let made = |v: &Value| v.as_str().is_some_and(|m| made.contains(m));
    let key = |v: &Value| match a.kind {
        AssetKind::Model => is(&v["model"]) || v["models"].as_array().is_some_and(|m| m.iter().any(is)),
        AssetKind::Prefab => is(&v["prefab"]),
        AssetKind::Character => is(&v["character"]),
        AssetKind::Sprite => is(&v["sprite"]) || is(&v["sprite"]["image"]),
        AssetKind::Effect => is(&v["effect"]) || is(&v["effect"]["name"]),
        AssetKind::Material if is(&v["material"]) => true,
        AssetKind::Material => {
            let paint = v["paint"].as_object();
            paint.is_some_and(|p| p.values().any(is))
                || made(&v["model"]) && !paint.is_some_and(|p| p.contains_key(&a.name))
        }
        _ => false,
    };
    let list = cx.ed.docs.list();
    let p = &cx.ed.docs.p;
    let mut out = vec![];
    for i in list.iter() {
        if p.values(i.id).is_some_and(key) {
            out.push(i.id.into());
        } else if matches!(a.kind, AssetKind::Model | AssetKind::Material) {
            let rows = p.rows(i.id).into_iter().map(|r| Item::row(i.id, r));
            out.extend(rows.filter(|r| p.get(*r, "model").is_some_and(|m| is(&m) || made(&m))));
        }
    }
    out
}
/// Sieht ein Ding mit diesem Modell und diesem Tausch nach `name` aus?
pub fn wears(a: &Assets, model: &str, paint: Option<&BTreeMap<String, String>>, name: &str) -> bool {
    let Some(m) = a.models.get(model) else { return false };
    m.materials.iter().any(|m| paint.and_then(|p| p.get(m)).unwrap_or(m) == name)
}

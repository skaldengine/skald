use super::{commands::add, run, title};
use crate::{
    asset::{Asset, AssetKind},
    editor::Editor,
};
use anyhow::{Context, Result};
use skald_edit::{Item, Project, Value, json};

pub fn from_asset(p: &mut Project, file: &str, parent: Option<Item>, asset: &Asset, pos: Value) -> Result<Item> {
    let stem = asset.name.rsplit('/').next().unwrap_or(&asset.name);
    let mut more = json!({ "with": { "pos": pos } });
    let key = match asset.kind {
        AssetKind::Prefab => {
            more["prefab"] = asset.name.as_str().into();
            None
        }
        AssetKind::Character => Some("character"),
        AssetKind::Effect => Some("effect"),
        AssetKind::Sprite => Some("sprite"),
        AssetKind::Sound => Some("sound"),
        _ => Some("model"),
    };
    if let Some(key) = key {
        more["with"][key] = asset.name.as_str().into();
    }
    let all = p.objects(file).context("there is no scene for it")?;
    let front = parent.and_then(|i| p.object_at(i)).filter(|(all, i)| !all.is_root(*i));
    let front = front.map(|(all, i)| format!("{}/", all.path(i))).unwrap_or_default();
    let mut names = std::iter::once(stem.to_string()).chain((2..).map(|n| format!("{stem}_{n}")));
    more["name"] = names.find(|n| all.at(&format!("{front}{n}")).is_none()).unwrap_or_default().into();
    p.transact(&format!("Place {stem}"), |p| add(p, file, parent, more))
}
pub fn into_prefab(ed: &mut Editor, items: &[Item]) -> Option<String> {
    let item = *items.first()?;
    let (all, i) = ed.docs.p.object_at(item)?;
    let stem = title(&all, i).split('#').next().unwrap_or("object").to_string();
    let mut names = std::iter::once(stem.clone()).chain((2..).map(|n| format!("{stem}_{n}")));
    let name = names.find(|n| !ed.docs.p.has(&format!("prefabs/{n}.toml")))?;
    let answer = run(&mut ed.docs.p, "prefab.make", &items[..1], json!({ "name": name }));
    let answer = ed.told(answer)?;
    let file = answer.more.get("file").and_then(Value::as_str)?.to_string();
    ed.library.again();
    Some(file)
}

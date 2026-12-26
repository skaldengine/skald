use crate::see::space::{
    Shelf, Space,
    rest::{REACH, Thing, drops},
};
use anyhow::{Context, Result};
use glam::Vec3;
use serde_json::{Map, Value, json};
use skald_core::{
    assets::{Assets, Folder},
    script::Game,
    world::{Entity, World},
};
use skald_edit::{Origin, Standing};
use std::collections::BTreeMap;

pub fn measured(folder: &Folder, models: &[String]) -> Result<BTreeMap<String, [[f64; 3]; 2]>> {
    let a = Assets::open(&folder.root, &name_of(folder))?;
    let one = |name: &String| {
        let model = a.mesh(name).ok()?;
        Some((name.clone(), [model.info.min, model.info.max].map(|p| p.as_dvec3().to_array())))
    };
    Ok(models.iter().filter_map(one).collect())
}
pub fn falls(folder: &Folder, scene: &str, all: &[Standing]) -> Result<Map<String, Value>> {
    let mut a = Assets::open(&folder.root, &name_of(folder))?;
    a.load_infos(&a.needs_of(scene)?.models)?;
    let w = Game::world(&a, scene)?;
    let thing = |s: &Standing| -> Result<Thing> {
        let e = stands(&w, s).with_context(|| format!("'{}' is not in the scene when it is loaded", s.path))?;
        Ok(Thing { ids: w.tree.stretch(e.id), pos: e.pos })
    };
    let things: Vec<Thing> = all.iter().map(thing).collect::<Result<_>>()?;
    let mid = things.iter().map(|t| t.pos).sum::<Vec3>() / things.len().max(1) as f32;
    let far = things.iter().map(|t| t.pos.distance(mid)).fold(0.0, f32::max) + 2.0 * REACH;
    let space = Space::new(&a, &w, &mut Shelf::default(), mid, far)?;
    let short = |d: f32| json!((f64::from(d) * 1e3).round() / 1e3);
    let down = drops(&space, &things).into_iter().map(|d| d.map_or(Value::Null, short));
    Ok(all.iter().map(|s| s.path.clone()).zip(down).collect())
}
fn stands<'w>(w: &'w World, s: &Standing) -> Option<&'w Entity> {
    if let Some(e) = w.find(&s.path).and_then(|id| w.get(id)) {
        return Some(e);
    }
    let (stated, made) = (s.stated.as_ref()?, s.made.as_ref()?);
    let is = |o: &Origin, at: &(String, u32)| (&*o.file, o.line) == (at.0.as_str(), at.1);
    w.entities.iter().find(|e| {
        let hangs = w.tree.parent(e.id).is_some();
        let from = e.origin.as_deref().filter(|o| hangs == s.hangs && is(o.root(), stated));
        from.is_some_and(|o| !hangs || is(o, made))
    })
}
fn name_of(folder: &Folder) -> String {
    let last = folder.game.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if folder.root.game(&last) == folder.game {
        return last;
    }
    let inside = folder.game.strip_prefix(folder.root.join("")).unwrap_or(&folder.game);
    format!("../{}", inside.display())
}

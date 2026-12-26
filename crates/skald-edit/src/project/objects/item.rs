use super::{
    Layer, Stage,
    keys::is_own,
    spot::{Stand, World, like},
    values::{deep, own_field, usual},
    view::entry,
};
use crate::{Item, Value, json, project::Project, schema::equal, text::Path};
use anyhow::{Context, Result, ensure};
use glam::{DVec2, DVec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WorldPlace {
    pub pos: DVec3,
    pub deg: DVec3,
    pub scale: DVec3,
    pub carried: bool,
    pub ground: bool,
    pub soil: Option<DVec2>,
}

fn split(path: &str) -> Option<Vec<String>> {
    Path::parse(path).ok().map(|p| p.parts().to_vec()).filter(|p| !p.is_empty())
}

impl Project {
    pub(in crate::project) fn part_written(&self, i: Item, path: &str) -> Option<Value> {
        let layer = Layer { id: i.thing, part: self.part_in(i)?.to_string() };
        deep(self.layer(&layer)?, &split(path)?).cloned()
    }
    pub(in crate::project) fn object_value(&self, i: Item, path: &str) -> Option<Value> {
        let way = split(path)?;
        if way.len() < 2 && !is_own(&way) {
            return if i.is_part() { self.part_written(i, path) } else { None };
        }
        let (all, at) = self.object_at(i)?;
        self.full(entry(&all, at)).get(&way).or_else(|| usual(&self.components, &way))
    }
    fn found(&self, i: Item) -> Result<(Stage, std::sync::Arc<super::Objects>, usize)> {
        let (all, at) = self.object_at(i).context("the object does not exist any more")?;
        let stage = Stage::of(&all.file()).context("the object is not part of a scene")?;
        Ok((stage, all, at))
    }
    pub(in crate::project) fn is_short(&self, i: Item, path: &str) -> bool {
        let Some((word, _)) = path.split_once('.') else { return false };
        let is_object = self.sort(i.thing).is_some_and(|s| matches!(s.key, "object" | "root"));
        let Some(values) = self.values(i.thing).filter(|_| is_object && own_field(word).is_none()) else {
            return false;
        };
        match values.get(word) {
            Some(v) => !v.is_object() && !v.is_array(),
            None if values.get("prefab").is_none() => false,
            None => self.object_at(i).is_some_and(|(all, at)| self.full(entry(&all, at)).components.contains_key(word)),
        }
    }
    pub(in crate::project) fn write_part(&mut self, i: Item, path: &str, value: Value) -> Result<()> {
        let (stage, all, at) = self.found(i)?;
        let some = self.set_key(&stage, entry(&all, at), path, value, false)?;
        ensure!(some, "'{}' has no component for {path}", all.path(at));
        Ok(())
    }
    pub(in crate::project) fn clear_part(&mut self, i: Item, path: &str) -> Result<()> {
        let (_, all, at) = self.found(i)?;
        let way = self.way(path)?;
        let entry = entry(&all, at);
        let layer = entry.layers.first().cloned().context("the object writes nothing itself")?;
        self.unset_way(entry, &layer, &way).map(drop)
    }
    pub fn world_place(&self, i: impl Into<Item>) -> Option<WorldPlace> {
        let (all, at) = self.object_at(i)?;
        let World { stand, carried, ground } = self.world(&all.outline, Some(at));
        let mut next = Some(at).filter(|_| ground);
        let mut soil = None;
        while let Some(here) = next {
            if self.full(entry(&all, here)).own.get("ground") == Some(&json!(true)) {
                let at = self.world(&all.outline, Some(here)).stand.pos;
                soil = Some(DVec2::new(at.x, at.z));
                break;
            }
            next = all.parent(here);
        }
        let own = self.full(entry(&all, at)).own.get("ground") == Some(&json!(true));
        Some(WorldPlace { pos: stand.pos, deg: stand.deg, scale: stand.scale, carried, ground: own, soil })
    }
    pub fn place_in_world(
        &mut self,
        i: impl Into<Item>,
        pos: Option<DVec3>,
        deg: Option<DVec3>,
        scale: Option<DVec3>,
    ) -> Result<()> {
        let (stage, all, at) = self.found(i.into())?;
        let entry = entry(&all, at);
        let own = Stand::of(&self.full(entry));
        let above = self.world(&all.outline, entry.parent).stand;
        let now = above.below(&own);
        let new = Stand { pos: pos.unwrap_or(now.pos), deg: deg.unwrap_or(now.deg), scale: scale.unwrap_or(now.scale) };
        let given = [pos.is_some(), deg.is_some(), scale.is_some()];
        let values = new.seen_from(&above).values();
        self.edit("Move an object", |p| {
            for (((key, value), (_, old)), given) in values.into_iter().zip(own.values()).zip(given) {
                if given && !equal(&value, &old) {
                    let written = p.full(entry).own.get(key).cloned();
                    p.set_key(&stage, entry, key, like(written.as_ref(), value), true)?;
                }
            }
            Ok(())
        })
    }
}

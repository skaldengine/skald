use super::{
    Entry, Outline, Stage,
    outline::is_below,
    spot::{Stand, like},
};
use crate::{
    Value,
    arrange::{Bounds, Edge, follow, line_up, spread},
    json,
    project::Project,
};
use anyhow::{Result, ensure};
use glam::DVec3;
use std::collections::BTreeSet;

const STILL: f32 = 0.0005;

pub(crate) enum Order {
    Line(Edge),
    Even,
    Gap(f32),
}

impl Project {
    fn model_of(&self, entry: &Entry) -> Option<String> {
        Some(self.full(entry).components.get("model")?.get("name")?.as_str()?.to_string())
    }
    fn parts_of_one<'o>(&self, outline: &'o Outline, top: usize) -> impl Iterator<Item = (usize, &'o Entry)> {
        let path = &outline.all[top].path;
        outline.all.iter().enumerate().filter(move |(k, e)| *k == top || is_below(&e.path, path))
    }
    pub(crate) fn models_in(&self, stage: &Stage, what: &Value) -> Result<Vec<String>> {
        let outline = self.outline(stage);
        let hits = outline.find_all(self, what)?;
        let parts = hits.iter().flat_map(|i| self.parts_of_one(&outline, *i));
        let all: BTreeSet<String> = parts.filter_map(|(_, e)| self.model_of(e)).collect();
        Ok(all.into_iter().collect())
    }
    fn bounds(&self, outline: &Outline, top: usize, unknown: &mut BTreeSet<String>) -> Bounds {
        let mut points: Vec<DVec3> = vec![];
        for (k, entry) in self.parts_of_one(outline, top) {
            let Some(model) = self.model_of(entry) else { continue };
            let stand = self.world(outline, Some(k)).stand;
            let Some(ends) = self.sizes.get(&model) else {
                points.push(stand.pos);
                unknown.insert(model);
                continue;
            };
            let corner = |n: usize| DVec3::from_array(std::array::from_fn(|axis| ends[(n >> axis) & 1][axis]));
            points.extend((0..8).map(|n| stand.point(corner(n))));
        }
        let own = self.world(outline, Some(top)).stand.pos.as_vec3();
        Bounds::of(points.into_iter().map(|p| p.as_vec3())).unwrap_or(Bounds { lo: own, hi: own })
    }
    pub(crate) fn arrange_objects(
        &mut self,
        stage: &Stage,
        what: &Value,
        axis: usize,
        order: &Order,
    ) -> Result<Vec<String>> {
        let (outline, hits) = self.opened(stage, what)?;
        let hits = outline.tops(hits);
        ensure!(hits.len() > 1, "name at least two objects, the first one stays where it is");
        let mut unknown = BTreeSet::new();
        let mut boxes = vec![];
        for i in &hits {
            let (path, world) = (outline.all[*i].shown(), self.world(&outline, Some(*i)));
            ensure!(!world.carried, "'{path}' hangs on a figure, so nobody knows where it is before the game runs");
            ensure!(
                axis != 1 || !world.ground,
                "'{path}' stands on the terrain, its height is not in the file. Only x and z can be changed"
            );
            boxes.push(self.bounds(&outline, *i, &mut unknown));
        }
        let (word, by) = match order {
            Order::Line(edge) => ("Line up", line_up(&boxes, axis, *edge, 0)),
            Order::Even => ("Spread", spread(&boxes, axis)),
            Order::Gap(gap) => ("Spread", follow(&boxes, axis, *gap)),
        };
        self.call(&format!("{word} {}", outline.told(&hits)));
        for (i, by) in hits.iter().zip(by).filter(|m| m.1.length() > STILL) {
            self.push(stage, &outline, &outline.all[*i], by.as_dvec3())?;
        }
        let told = |m| format!("the size of the model {m} is not known, so its origin was taken");
        Ok(unknown.into_iter().map(told).collect())
    }
    pub(super) fn push(&mut self, stage: &Stage, outline: &Outline, entry: &Entry, by: DVec3) -> Result<()> {
        let above = self.world(outline, entry.parent).stand;
        let full = self.full(entry);
        let own = Stand::of(&full);
        let mut world = above.below(&own);
        world.pos += by;
        let mut pos = world.seen_from(&above).pos;
        if full.own.get("ground") == Some(&json!(true)) {
            pos.y = own.pos.y;
        }
        let [(key, value), ..] = Stand { pos, ..own }.values();
        self.set_key(stage, entry, key, like(full.own.get(key), value), false).map(drop)
    }
}

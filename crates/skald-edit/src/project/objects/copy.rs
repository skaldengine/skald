use super::{
    Outline, Stage,
    names::{Move, mapped, paths, resolve, word_for},
    outline::{Entry, is_below, join},
    relocate::{Aim, Moved, plain_name},
    rename::twice,
    slot::Beside,
    spot::{Stand, like},
};
use crate::{
    ThingId, Value, json,
    project::{Project, carry::round, fresh},
    text::{Block, Path, Style, write_value},
};
use anyhow::{Context, Result, ensure};
use glam::DVec3;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug)]
pub(crate) struct Twins<'a> {
    pub count: usize,
    pub step: [f64; 3],
    pub to: Option<&'a str>,
}
struct Made {
    from: String,
    to: String,
    ids: BTreeMap<ThingId, ThingId>,
}
impl Made {
    fn entry(&self, old: &Entry) -> Option<Entry> {
        let mut copy = old.clone();
        for layer in &mut copy.layers {
            if let Some(new) = self.ids.get(&layer.id) {
                layer.id = *new;
            }
        }
        copy.path = mapped(&old.path, &[self.step()]);
        (copy.layers != old.layers).then_some(copy)
    }
    fn step(&self) -> Move {
        Move { id: None, from: self.from.clone(), to: self.to.clone(), alone: false }
    }
}

impl Project {
    pub(crate) fn copy_objects(&mut self, stage: &Stage, what: &Value, how: &Twins) -> Result<Moved> {
        let outline = self.outline(stage);
        let hits = outline.tops(outline.find_all(self, what)?);
        let above = how.to.map(|to| outline.one(self, to)).transpose()?;
        ensure!((1..=1000).contains(&how.count), "count has to be between 1 and 1000");
        self.call(&format!("Copy {}", outline.told(&hits)));
        let (mut out, mut heads, mut all) = (Moved::default(), vec![], vec![]);
        let mut taken: Vec<Move> = vec![];
        for i in hits {
            let entry = &outline.all[i];
            let id = self.own_block(&outline, entry)?;
            let path = entry.shown();
            ensure!(!twice(&outline, &entry.path), "the name '{path}' is used twice, rename one of them first");
            let parent = above.or(entry.parent);
            let front = outline.path_of(parent)?;
            let below = if entry.named { self.subtree(&outline, &entry.path) } else { vec![] };
            let ids: Vec<ThingId> = std::iter::once(id).chain(below.into_iter().filter(|b| *b != id)).collect();
            let blocks = ids.iter().map(|i| self.block(*i).cloned().context("the object does not exist any more"));
            let blocks: Vec<Arc<Block>> = blocks.collect::<Result<_>>()?;
            let mut last: Option<ThingId> = None;
            for n in 1..=how.count {
                let to = if entry.named || !front.is_empty() {
                    join(front, &outline.free(front, entry.name(), &taken))
                } else {
                    entry.path.clone()
                };
                let (file, at) = match last {
                    Some(last) => self.need(last).map(|(file, at)| (file, at + 1))?,
                    None if above.is_none() => self.slot(&outline, None, Some(Beside::After(i)))?,
                    None => {
                        let now = self.outline(stage);
                        let parent = above.and_then(|a| now.at(&outline.all[a].path));
                        self.slot(&now, parent, None)?
                    }
                };
                let new: Vec<ThingId> = ids.iter().map(|_| fresh(&mut self.next)).collect();
                let twins = blocks.iter().zip(&new).map(|(b, id)| Arc::new(b.with_id(*id))).collect();
                self.put_at(&file, at, twins)?;
                last = new.last().copied();
                let made =
                    Made { from: entry.path.clone(), to: to.clone(), ids: ids.iter().copied().zip(new).collect() };
                self.name_twins(entry, &blocks, &made, !front.is_empty())?;
                let twin = made.entry(entry).context("the copy cannot be found")?;
                if above.is_some() {
                    let (from, to) = (self.world(&outline, entry.parent), self.world(&outline, parent));
                    out.warnings.extend(self.stay(&twin, &from, &to)?);
                }
                self.step_aside(stage, &twin, DVec3::from_array(how.step) * n as f64)?;
                taken.push(Move { id: None, from: String::new(), to, alone: true });
                heads.push(made.ids[&id]);
                all.push(made);
            }
        }
        self.point_inside(&outline, &all, &mut out)?;
        let after = self.outline(stage);
        out.paths = heads.iter().filter_map(|id| after.of(*id)).map(|e| e.path.clone()).collect();
        Ok(out)
    }
    fn name_twins(&mut self, head: &Entry, blocks: &[Arc<Block>], made: &Made, below: bool) -> Result<()> {
        if !head.named && !below {
            return Ok(());
        }
        for (i, block) in blocks.iter().enumerate() {
            let old = block.values().get("name").and_then(Value::as_str).unwrap_or_default();
            let name = if i == 0 { made.to.clone() } else { mapped(old, &[made.step()]) };
            self.change(made.ids[&block.id], |b| b.write(&Path::parse("name")?, Some(&json!(name)), Style::default()))?;
        }
        Ok(())
    }
    fn step_aside(&mut self, stage: &Stage, twin: &Entry, by: DVec3) -> Result<()> {
        if by == DVec3::ZERO {
            return Ok(());
        }
        let full = self.full(twin);
        let pos = (Stand::of(&full).pos + by).to_array().map(round);
        self.set_key(stage, twin, "pos", like(full.own.get("pos"), json!(pos)), false).map(drop)
    }
    fn point_inside(&mut self, before: &Outline, all: &[Made], out: &mut Moved) -> Result<()> {
        let after = self.outline(&before.stage);
        let (old, new) = (paths(before), paths(&after));
        let mut own = Moved::default();
        for made in all {
            for entry in before.all.iter().filter(|e| e.path == made.from || is_below(&e.path, &made.from)) {
                let Some(twin) = made.entry(entry) else { continue };
                for (way, word) in self.words_of(&twin) {
                    let Some(was) = resolve(&old, &entry.path, &word) else { continue };
                    let to = mapped(&was, &[made.step()]);
                    if resolve(&new, &twin.path, &word).as_ref() != Some(&to) {
                        let name = word_for(&new, &twin.path, &to, &word, was == word);
                        self.point(&twin, &twin.path, &way, &word, &name, &mut own)?;
                    }
                }
            }
        }
        out.warnings.extend(own.warnings);
        Ok(())
    }
    pub(crate) fn group_objects(&mut self, stage: &Stage, what: &Value, name: &str) -> Result<Moved> {
        plain_name(name)?;
        let outline = self.outline(stage);
        let mut hits = outline.tops(outline.find_all(self, what)?);
        hits.sort_unstable();
        let ids = hits.iter().map(|i| self.own_block(&outline, &outline.all[*i])).collect::<Result<Vec<_>>>()?;
        let mut above = outline.all[hits[0]].parent;
        while let Some(a) =
            above.filter(|a| hits.iter().any(|h| !is_below(&outline.all[*h].path, &outline.all[*a].path)))
        {
            above = outline.all[a].parent;
        }
        let path = join(outline.path_of(above)?, name);
        ensure!(outline.at(&path).is_none(), "there is already an object '{path}'");
        self.call(&format!("Group {} as {name}", outline.told(&hits)));
        let (file, at) = self.need(ids[0])?;
        let text = format!("[[object]]\nname = {}\n", write_value(&json!(path)));
        let block = Block::new(fresh(&mut self.next), "object", true, &text);
        self.put_at(&file, at, vec![Arc::new(block)])?;
        let all: Vec<String> = hits.iter().map(|i| format!("/{}", outline.all[*i].path)).collect();
        let to = format!("/{path}");
        let moved = self.move_objects(stage, &json!(all), &Aim { to: Some(&to), ..Aim::default() })?;
        Ok(Moved { paths: vec![path], ..moved })
    }
}

use super::{
    PlayChange, PlayWhat, Played,
    compare::{Things, is_same, things, touched},
};
use crate::{
    ThingId,
    project::{
        Project,
        file::{Blocks, File},
    },
    text::{Block, Path},
};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

struct Choice<'a> {
    played: &'a Played,
    start: Things<'a>,
    base: Things<'a>,
    now: Things<'a>,
    whole: BTreeSet<&'a str>,
}

impl Project {
    pub fn keep_played(&mut self, played: &Played, ticked: &[bool]) -> Result<usize> {
        self.keep_played_spread(played, ticked, &[])
    }
    pub fn keep_played_spread(&mut self, played: &Played, ticked: &[bool], spread: &[bool]) -> Result<usize> {
        let count = played.changes.iter().zip(ticked).filter(|(_, on)| **on).count();
        let title = if count == 1 { "change" } else { "changes" };
        let is_spread = |k: usize| spread.get(k).is_some_and(|on| *on);
        let own: Vec<bool> = ticked.iter().enumerate().map(|(k, on)| *on && !is_spread(k)).collect();
        self.edit(&format!("Keep {count} {title} from playing"), |p| {
            p.choose(played, &own)?;
            let mut lines = played.changes.iter().enumerate().filter(|(k, _)| is_spread(*k) && ticked[*k]);
            lines.try_for_each(|(_, l)| p.put_spread(l))
        })?;
        Ok(count)
    }
    pub fn drop_played(&mut self, played: &Played) -> Result<()> {
        self.edit("Discard the changes from playing", |p| {
            let files = touched([&played.base, &played.base, &played.now]);
            files.into_iter().for_each(|f| p.set_blocks(f, played.base.get(f)));
            Ok(())
        })
    }
    fn choose(&mut self, played: &Played, ticked: &[bool]) -> Result<()> {
        let files = touched([&played.start, &played.base, &played.now]);
        let of = |t| things(t, &files);
        let whole = whole(played, ticked, &files);
        let c = Choice { played, start: of(&played.start), base: of(&played.base), now: of(&played.now), whole };
        let on = |k: &usize| ticked.get(*k).is_some_and(|on| *on);
        let lines = || (0..played.changes.len()).filter(on).map(|k| &played.changes[k]).filter(|l| !c.is_done(l));
        let mut values: BTreeMap<ThingId, Vec<&PlayChange>> = BTreeMap::new();
        for l in lines().filter(|l| matches!(l.what, PlayWhat::Key(_) | PlayWhat::Rows | PlayWhat::Text)) {
            values.entry(l.thing).or_default().push(l);
        }
        for (id, all) in values {
            self.choose_values(&c, id, &all).with_context(|| format!("{} could not be kept", all[0].name))?;
        }
        for l in lines().filter(|l| l.what == PlayWhat::NewFile) {
            let new = played.now.get(&l.file).context("the new file is gone")?;
            let stays = |b: &&Arc<Block>| c.base.get(&b.id).is_none_or(|at| at.file == l.file);
            let blocks: Blocks = new.iter().filter(stays).cloned().collect();
            self.set_blocks(&l.file, Some(&blocks));
        }
        for l in lines() {
            match &l.what {
                PlayWhat::Moved(to) => {
                    let block = self.take(&BTreeSet::from([l.thing]))?;
                    self.put_near(&c, to, block)?;
                }
                PlayWhat::Added => {
                    let block = c.now.get(&l.thing).context("the new object is gone")?.block;
                    let twice = !block.list && self.table(&l.file, &block.key).is_some();
                    ensure!(!twice, "{} already has a [{}]", l.file, block.key);
                    self.put_near(&c, &l.file, vec![block.clone()])?;
                }
                _ => {}
            }
        }
        for l in lines() {
            match l.what {
                PlayWhat::Removed if self.exists(l.thing) => drop(self.take(&BTreeSet::from([l.thing]))?),
                PlayWhat::NoFile => self.clear_file(&c, &l.file),
                PlayWhat::Order => self.sort_like(&c, &l.file),
                _ => {}
            }
        }
        for file in &c.whole {
            self.set_blocks(file, played.now.get(*file));
        }
        Ok(())
    }
    fn choose_values(&mut self, c: &Choice, id: ThingId, lines: &[&PlayChange]) -> Result<()> {
        let new = c.now.get(&id).context("the object is gone")?.block;
        let old = c.base.get(&id).context("the object is gone")?.block;
        let count = c.played.changes.iter().filter(|l| l.thing == id && is_value(l)).count();
        let own = c.start.get(&id).is_some_and(|w| w.block.same(old));
        if own && count == lines.len() {
            return self.change(id, |b| {
                *b = (**new).clone();
                Ok(())
            });
        }
        self.change(id, |b| {
            for l in lines {
                match &l.what {
                    PlayWhat::Key(key) => b.set(&Path::parse(key)?, Some(&l.new).filter(|v| !v.is_null()))?,
                    PlayWhat::Rows => new.rows().into_iter().for_each(|r| b.set_rows(r.clone())),
                    _ => *b = (**new).clone(),
                }
            }
            Ok(())
        })
    }
    fn put_near(&mut self, c: &Choice, file: &str, new: Vec<Arc<Block>>) -> Result<()> {
        let like = c.played.now.get(file).context("the file is gone")?;
        if self.files.get(file).is_none_or(|f| f.is_gone()) {
            self.set_blocks(file, Some(&like[..1].to_vec()));
        }
        let id = new.first().map(|b| b.id);
        let above = like.iter().take_while(|b| Some(b.id) != id).filter(|b| b.is_thing());
        let here = &self.files[file];
        let near = above.map(|b| b.id).filter(|b| here.position(*b).is_some()).last();
        let after = near.or_else(|| here.blocks.first().map(|b| b.id));
        self.put(file, after, new).map(drop)
    }
    fn clear_file(&mut self, c: &Choice, file: &str) {
        let Some(f) = self.files.get(file) else { return };
        let stays: Blocks = f.blocks.iter().skip(1).filter(|b| c.now.contains_key(&b.id)).cloned().collect();
        let blocks: Blocks = f.blocks.iter().take(1).cloned().chain(stays.iter().cloned()).collect();
        self.set_blocks(file, Some(&blocks).filter(|_| !stays.is_empty()));
    }
    fn sort_like(&mut self, c: &Choice, file: &str) {
        let (Some(like), Some(f)) = (c.played.now.get(file), self.files.get(file)) else { return };
        let place: BTreeMap<ThingId, usize> =
            like.iter().enumerate().filter(|(_, b)| b.is_thing()).map(|(nr, b)| (b.id, nr)).collect();
        let mut blocks = f.blocks.clone();
        let slots: Vec<usize> = (0..blocks.len()).filter(|k| place.contains_key(&blocks[*k].id)).collect();
        let mut sorted: Blocks = slots.iter().map(|k| blocks[*k].clone()).collect();
        sorted.sort_by_key(|b| place[&b.id]);
        for (slot, b) in slots.into_iter().zip(sorted) {
            blocks[slot] = b;
        }
        let last = blocks.len();
        for (nr, b) in blocks.iter_mut().enumerate().skip(1) {
            let (text, more) = (b.to_text(), nr + 1 < last);
            if b.is_thing() && text.ends_with("\n\n") != more {
                let mut new = (**b).clone();
                new.renew(&format!("{}{}", text.trim_end_matches('\n'), if more { "\n\n" } else { "\n" }));
                *b = Arc::new(new);
            }
        }
        self.set_blocks(file, Some(&blocks));
    }
    fn set_blocks(&mut self, file: &str, blocks: Option<&Blocks>) {
        let there = self.files.contains_key(file);
        if !there && blocks.is_none() {
            return;
        }
        self.touch(file);
        let f = self.files.entry(file.into()).or_insert_with(|| File { blocks: vec![], disk: None });
        f.blocks = blocks.cloned().unwrap_or_default();
        if blocks.is_none() && f.disk.is_none() {
            self.files.remove(file);
        }
    }
}
impl Choice<'_> {
    fn is_done(&self, l: &PlayChange) -> bool {
        l.files().all(|f| self.whole.contains(f))
    }
}
fn is_value(l: &PlayChange) -> bool {
    matches!(l.what, PlayWhat::Key(_) | PlayWhat::Rows | PlayWhat::Text)
}
fn whole<'a>(played: &Played, ticked: &[bool], files: &BTreeSet<&'a str>) -> BTreeSet<&'a str> {
    let mut all: BTreeMap<&str, bool> = BTreeMap::new();
    for (l, on) in played.changes.iter().zip(ticked) {
        for f in l.files() {
            *all.entry(f).or_insert(true) &= *on && l.meanwhile.is_none();
        }
    }
    let own = |f: &str| is_same(played.start.get(f), played.base.get(f));
    files.iter().copied().filter(|f| all.get(f) == Some(&true) && own(f)).collect()
}

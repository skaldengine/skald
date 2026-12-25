use super::{
    Entry, Outline,
    outline::{is_below, parent},
};
use crate::{
    ThingId,
    project::{Project, query::text},
    text::Block,
};
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Beside {
    Before(usize),
    After(usize),
}
impl Beside {
    pub fn sibling(self) -> usize {
        match self {
            Self::Before(i) | Self::After(i) => i,
        }
    }
}
fn belongs(block: &Block, path: &str) -> bool {
    block.is_object() && block.list && is_below(text(block, "name"), path)
}

impl Project {
    pub(super) fn slot(
        &self,
        outline: &Outline,
        above: Option<usize>,
        beside: Option<Beside>,
    ) -> Result<(String, usize)> {
        if let Some(beside) = beside {
            let sibling = &outline.all[beside.sibling()];
            let id = sibling.own().with_context(|| format!("'{}' comes from a prefab", sibling.shown()))?;
            let (file, at) = self.need(id)?;
            return Ok(match beside {
                Beside::Before(_) => (file, at),
                Beside::After(_) => self.behind(sibling, &file, at),
            });
        }
        let siblings = outline.all.iter().filter(|e| e.parent == above && !e.lost && !e.path.is_empty());
        let main = outline.stage.main();
        let mut last = None;
        for entry in siblings {
            let Some((file, at)) = entry.own().and_then(|id| self.at(id)) else { continue };
            if above.is_some_and(|a| !outline.all[a].path.is_empty()) || file == main {
                last = Some((entry, file.to_string(), at));
            }
        }
        if let Some((entry, file, at)) = last {
            return Ok(self.behind(entry, &file, at));
        }
        let mut next = above;
        while let Some(entry) = next.map(|i| &outline.all[i]) {
            if let Some(id) = entry.own() {
                let (file, at) = self.need(id)?;
                return Ok(self.behind(entry, &file, at));
            }
            next = entry.parent;
        }
        let blocks = &self.files.get(&main).with_context(|| format!("{main} is not open"))?.blocks;
        let last = blocks.iter().rposition(|b| b.is_object());
        Ok((main, last.map_or(blocks.len(), |i| i + 1)))
    }
    fn behind(&self, entry: &Entry, file: &str, at: usize) -> (String, usize) {
        let more = &self.files[file].blocks[at + 1..];
        let path = Some(entry.path.as_str()).filter(|p| !p.is_empty() && entry.named);
        let below = path.map_or(0, |path| more.iter().take_while(|b| belongs(b, path)).count());
        (file.into(), at + 1 + below)
    }
    pub(super) fn subtree(&self, outline: &Outline, path: &str) -> Vec<ThingId> {
        let files = self.stage_files(&outline.stage);
        let all = files.iter().flat_map(|f| self.objects_of(f)).filter(|b| b.list);
        let hit = |b: &&Arc<Block>| text(b, "name") == path || belongs(b, path);
        all.filter(hit).map(|b| b.id).collect()
    }
    pub(super) fn place_blocks(&mut self, ids: &[ThingId], file: &str, at: usize) -> Result<()> {
        ensure!(!ids.is_empty(), "there is nothing to move");
        let behind = self.files[file].blocks[..at].iter().rev().find(|b| b.is_thing() && !ids.contains(&b.id));
        let behind = behind.map(|b| b.id).with_context(|| format!("{file} has no place for it"))?;
        let gap = self.files[file].blocks[..at].iter().rev().take_while(|b| b.id != behind);
        let gap = gap.filter(|b| !b.is_thing()).count();
        let mut blocks = self.lift(ids)?;
        blocks.sort_by_key(|b| ids.iter().position(|id| *id == b.id));
        let at = self.files[file].position(behind).with_context(|| format!("{file} has no place for it"))?;
        self.put_at(file, at + 1 + gap, blocks).map(drop)
    }
    pub(super) fn lift(&mut self, ids: &[ThingId]) -> Result<Vec<Arc<Block>>> {
        let ends = |p: &Self| -> Vec<(String, bool)> {
            p.files
                .iter()
                .map(|(name, f)| (name.clone(), f.blocks.last().is_some_and(|b| b.to_text().ends_with("\n\n"))))
                .collect()
        };
        let before = ends(self);
        let out = self.take(&ids.iter().copied().collect())?;
        for ((name, was), (_, is)) in before.into_iter().zip(ends(self)) {
            let file = self.files.get_mut(&name).filter(|_| is && !was);
            if let Some(last) = file.and_then(|f| f.blocks.last_mut()) {
                let mut block = (**last).clone();
                block.renew(&format!("{}\n", block.to_text().trim_end_matches('\n')));
                *last = Arc::new(block);
            }
        }
        Ok(out)
    }
    pub(super) fn is_part(&self, entry: &Entry) -> bool {
        entry.own().is_none() && !entry.path.is_empty()
    }
    pub(super) fn holder<'o>(&self, outline: &'o Outline, path: &str) -> Option<&'o Entry> {
        let mut path = path;
        loop {
            let entry = outline.at(path).map(|i| &outline.all[i])?;
            if entry.own().is_some() || path.is_empty() {
                return Some(entry);
            }
            path = parent(path);
        }
    }
}

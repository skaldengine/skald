use super::{Objects, Stage, outline::word_of};
use crate::{
    Item, RowId, ThingId, Value,
    project::{Project, file::Blocks},
    text::Block,
};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

const PARTS: u32 = 1 << 31;

#[derive(Default)]
pub(in crate::project) struct Held {
    stages: RefCell<HashMap<String, Kept>>,
    parts: RefCell<Parts>,
}
struct Kept {
    stand: (u64, usize),
    files: Vec<(String, Option<Blocks>)>,
    all: Arc<Objects>,
}
#[derive(Default)]
struct Parts {
    list: Vec<(ThingId, Arc<str>)>,
    rows: HashMap<(ThingId, Arc<str>), RowId>,
}
impl Held {
    pub fn forget(&mut self) {
        self.stages.borrow_mut().clear();
    }
}
impl Item {
    pub fn is_part(&self) -> bool {
        self.row.is_some_and(|r| r.0 >= PARTS)
    }
}
fn alike(old: &Arc<Block>, new: &Arc<Block>) -> bool {
    if Arc::ptr_eq(old, new) {
        return true;
    }
    let (a, b) = (old.values(), new.values());
    let same = |key: &str| a.get(key) == b.get(key);
    let unnamed = a.get("name").is_none();
    old.id == new.id
        && (&old.key, old.list) == (&new.key, new.list)
        && ["name", "prefab", "without"].iter().all(|k| same(k))
        && (!unnamed || word_of(a) == word_of(b))
}

impl Project {
    pub fn objects(&self, file: &str) -> Option<Arc<Objects>> {
        let stage = Stage::of(file)?;
        let main = stage.main();
        let stand = (self.revision, self.files.len());
        let mut stages = self.held.stages.borrow_mut();
        if let Some(kept) = stages.get_mut(&main) {
            if kept.stand == stand && !self.is_open() {
                return Some(kept.all.clone());
            }
            if self.still(&stage, kept) {
                kept.stand = stand;
                return Some(kept.all.clone());
            }
        }
        let all = Arc::new(self.stage_objects(&stage));
        let files = self.files_below(&stage);
        stages.insert(main, Kept { stand, files, all: all.clone() });
        Some(all)
    }
    fn still(&self, stage: &Stage, kept: &mut Kept) -> bool {
        let own = self.stage_files(stage);
        if kept.files.len() < own.len() || !own.iter().zip(&kept.files).all(|(now, old)| *now == old.0) {
            return false;
        }
        kept.files.iter_mut().all(|(file, old)| {
            let now = self.files.get(file.as_str()).filter(|f| !f.is_gone()).map(|f| &f.blocks);
            match (old, now) {
                (Some(old), Some(now)) => {
                    let same = old.len() == now.len() && old.iter().zip(now).all(|(a, b)| alike(a, b));
                    if same {
                        let moved = old.iter_mut().zip(now).filter(|(a, b)| !Arc::ptr_eq(a, b));
                        moved.for_each(|(a, b)| *a = b.clone());
                    }
                    same
                }
                (None, None) => true,
                _ => false,
            }
        })
    }
    fn files_below(&self, stage: &Stage) -> Vec<(String, Option<Blocks>)> {
        let mut open = self.stage_files(stage);
        let mut seen: BTreeSet<String> = open.iter().cloned().collect();
        let mut at = 0;
        let mut out = vec![];
        while at < open.len() {
            let file = open[at].clone();
            at += 1;
            let blocks = self.files.get(&file).filter(|f| !f.is_gone()).map(|f| f.blocks.clone());
            for block in blocks.iter().flatten() {
                let Some(name) = block.values().get("prefab").and_then(Value::as_str) else { continue };
                let next = format!("prefabs/{name}.toml");
                if seen.insert(next.clone()) {
                    open.push(next);
                }
            }
            out.push((file, blocks));
        }
        out
    }
    pub fn object_item(&self, all: &Objects, i: usize) -> Option<Item> {
        let Some((thing, part)) = all.part(i) else { return self.root(&all.file()).map(Item::from) };
        if part.is_empty() {
            return Some(thing.into());
        }
        let key = (thing, Arc::<str>::from(part));
        let mut parts = self.held.parts.borrow_mut();
        if let Some(row) = parts.rows.get(&key) {
            return Some(Item::row(thing, *row));
        }
        let row = RowId(PARTS + parts.list.len() as u32);
        parts.list.push(key.clone());
        parts.rows.insert(key, row);
        Some(Item::row(thing, row))
    }
    pub(super) fn part_in(&self, i: Item) -> Option<Arc<str>> {
        let nr = i.row?.0.checked_sub(PARTS)?;
        let parts = self.held.parts.borrow();
        parts.list.get(nr as usize).filter(|p| p.0 == i.thing).map(|p| p.1.clone())
    }
    pub fn object_at(&self, i: impl Into<Item>) -> Option<(Arc<Objects>, usize)> {
        let i = i.into();
        let sort = self.sort(i.thing)?;
        if !matches!(sort.key, "object" | "root" | "") {
            return None;
        }
        let all = self.objects(sort.file)?;
        let at = match i.row {
            Some(_) => all.find(i.thing, &self.part_in(i)?),
            None if sort.key.is_empty() => all.is_prefab().then(|| all.at("/")).flatten(),
            None => all.find(i.thing, ""),
        };
        at.map(|at| (all, at))
    }
}

use super::Stage;
use crate::{
    ThingId, Value,
    project::{Project, query::text},
    text::Block,
};
use std::{
    collections::{BTreeMap, HashMap},
    rc::Rc,
    sync::Arc,
};

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Layer {
    pub id: ThingId,
    pub part: String,
}
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Entry {
    pub path: String,
    pub named: bool,
    pub prefab: Option<String>,
    pub layers: Vec<Layer>,
    pub parent: Option<usize>,
    pub lost: bool,
}
impl Entry {
    pub fn own(&self) -> Option<ThingId> {
        self.layers.first().filter(|l| l.part.is_empty()).map(|l| l.id)
    }
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or_default()
    }
    pub fn shown(&self) -> &str {
        if self.path.is_empty() { "/" } else { &self.path }
    }
}
#[derive(Clone, Debug)]
pub(crate) struct Outline {
    pub stage: Stage,
    pub all: Vec<Entry>,
}
impl Outline {
    pub fn at(&self, path: &str) -> Option<usize> {
        self.all.iter().position(|e| e.path == path)
    }
    pub fn of(&self, id: ThingId) -> Option<&Entry> {
        self.all.iter().find(|e| e.own() == Some(id))
    }
}

pub(in crate::project) fn join(above: &str, name: &str) -> String {
    match (above, name) {
        ("", _) => name.into(),
        (_, "") => above.into(),
        _ => format!("{above}/{name}"),
    }
}
pub(super) fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(above, _)| above)
}
pub(super) fn is_below(path: &str, above: &str) -> bool {
    above.is_empty() && !path.is_empty() || path.strip_prefix(above).is_some_and(|rest| rest.starts_with('/'))
}
pub(super) fn word_of(values: &Value) -> &str {
    let model = values.get("model").and_then(|m| m.as_str().or_else(|| m.get("name")?.as_str()));
    let word = values.get("prefab").and_then(Value::as_str).or(model).unwrap_or("object");
    word.rsplit('/').next().unwrap_or(word)
}

impl Project {
    pub(crate) fn outline(&self, stage: &Stage) -> Outline {
        self.outline_of(stage, false)
    }
    pub(super) fn outline_of(&self, stage: &Stage, left_out: bool) -> Outline {
        let mut builder = Builder { p: self, done: BTreeMap::new(), open: vec![], left_out };
        let all = match stage {
            Stage::Scene(_) => builder.sheet(&self.stage_files(stage), false),
            Stage::Prefab(name) => {
                builder.open.push(name.clone());
                builder.sheet(&[stage.main()], true)
            }
        };
        Outline { stage: stage.clone(), all: in_order(all) }
    }
    pub(super) fn objects_of(&self, file: &str) -> impl Iterator<Item = &Arc<Block>> {
        self.files.get(file).into_iter().flat_map(|f| &f.blocks).filter(|b| b.is_object())
    }
}
struct Builder<'p> {
    p: &'p Project,
    done: BTreeMap<String, Rc<Vec<Entry>>>,
    open: Vec<String>,
    left_out: bool,
}
impl Builder<'_> {
    fn prefab(&mut self, name: &str) -> Option<Rc<Vec<Entry>>> {
        if let Some(done) = self.done.get(name) {
            return Some(done.clone());
        }
        let file = format!("prefabs/{name}.toml");
        if self.open.iter().any(|o| o == name) || self.p.files.get(&file).is_none_or(|f| f.is_gone()) {
            return None;
        }
        self.open.push(name.into());
        let all = Rc::new(in_order(self.sheet(&[file], true)));
        self.open.pop();
        self.done.insert(name.into(), all.clone());
        Some(all)
    }
    fn sheet(&mut self, files: &[String], prefab: bool) -> Vec<Entry> {
        let p = self.p;
        let mut blocks: Vec<&Arc<Block>> = files.iter().flat_map(|f| p.objects_of(f)).collect();
        let root = blocks.iter().position(|b| !b.list).map(|i| blocks.remove(i));
        let mut out = match root.filter(|_| prefab) {
            Some(root) => self.stand(root, ""),
            None if prefab => vec![Entry::plain(String::new(), vec![])],
            None => vec![],
        };
        let mut count: BTreeMap<String, u32> = BTreeMap::new();
        for block in blocks.into_iter().filter(|b| b.list) {
            let name = text(block, "name");
            let first = out.len();
            if name.is_empty() {
                let word = word_of(block.values()).to_string();
                let n = count.entry(word.clone()).or_default();
                *n += 1;
                let path = format!("{word}#{n}");
                out.extend(self.stand(block, &path));
            } else {
                out.extend(self.stand(block, name));
            }
            out[first].named = !name.is_empty();
        }
        out
    }
    fn stand(&mut self, block: &Block, path: &str) -> Vec<Entry> {
        let layer = |part: &str| Layer { id: block.id, part: part.into() };
        let name = Some(text(block, "prefab")).filter(|n| !n.is_empty());
        let Some(inside) = name.and_then(|n| self.prefab(n)) else {
            let one = Entry::plain(path.into(), vec![layer("")]);
            return vec![Entry { prefab: name.map(String::from), ..one }];
        };
        let without = block.values().get("without").and_then(Value::as_array);
        let without: Vec<&str> = without.into_iter().flatten().filter_map(Value::as_str).collect();
        let stays = |e: &&Entry| self.left_out || !without.iter().any(|w| e.path == *w || is_below(&e.path, w));
        let mut out: Vec<Entry> = inside.iter().filter(stays).cloned().collect();
        for entry in &mut out {
            entry.layers.insert(0, layer(&entry.path));
            entry.path = join(path, &entry.path);
        }
        if let Some(root) = out.first_mut() {
            root.prefab = name.map(String::from);
        }
        out
    }
}
impl Entry {
    fn plain(path: String, layers: Vec<Layer>) -> Self {
        Self { path, named: true, prefab: None, layers, parent: None, lost: false }
    }
}
fn in_order(nodes: Vec<Entry>) -> Vec<Entry> {
    let mut places: HashMap<&str, usize> = HashMap::with_capacity(nodes.len());
    for (i, node) in nodes.iter().enumerate() {
        places.entry(&node.path).or_insert(i);
    }
    let (mut below, mut open, mut lost) = (vec![vec![]; nodes.len()], vec![], vec![false; nodes.len()]);
    for (i, node) in nodes.iter().enumerate() {
        let above = parent(&node.path);
        match places.get(above) {
            Some(p) if *p != i => below[*p].push(i),
            _ => {
                lost[i] = !above.is_empty();
                open.push((i, None));
            }
        }
    }
    open.reverse();
    let mut order = Vec::with_capacity(nodes.len());
    while let Some((i, above)) = open.pop() {
        open.extend(below[i].iter().rev().map(|b| (*b, Some(order.len()))));
        order.push((i, above));
    }
    let mut all: Vec<Option<Entry>> = nodes.into_iter().map(Some).collect();
    let ordered = order.into_iter().filter_map(|(i, parent)| Some(Entry { parent, lost: lost[i], ..all[i].take()? }));
    ordered.collect()
}

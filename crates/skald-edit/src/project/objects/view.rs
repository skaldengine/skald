use super::{
    Entry, Outline, Stage,
    make::PLACE,
    names::{paths, resolve, word_for},
    values::{Full, usual},
};
use crate::{ThingId, Value, project::Project};
use serde_json::Map;
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug)]
pub struct Objects {
    pub(super) outline: Outline,
    below: Vec<Vec<usize>>,
    top: Vec<usize>,
    places: HashMap<ThingId, Vec<usize>>,
    is_old: bool,
}
#[derive(Clone, Default, PartialEq, Debug)]
pub struct ObjectValues {
    full: Full,
}

impl Objects {
    pub(super) fn new(outline: Outline, is_old: bool) -> Self {
        let mut below = vec![vec![]; outline.all.len()];
        let (mut top, mut places) = (vec![], HashMap::<ThingId, Vec<usize>>::new());
        for (i, entry) in outline.all.iter().enumerate() {
            match entry.parent {
                Some(above) => below[above].push(i),
                None => top.push(i),
            }
            if let Some(layer) = entry.layers.first() {
                places.entry(layer.id).or_default().push(i);
            }
        }
        Self { outline, below, top, places, is_old }
    }
    pub fn len(&self) -> usize {
        self.outline.all.len()
    }
    pub fn is_empty(&self) -> bool {
        self.outline.all.is_empty()
    }
    pub fn is_old(&self) -> bool {
        self.is_old
    }
    pub fn file(&self) -> String {
        self.outline.stage.main()
    }
    pub fn is_prefab(&self) -> bool {
        self.outline.stage.is_prefab()
    }
    pub fn path(&self, i: usize) -> &str {
        self.outline.all[i].shown()
    }
    pub fn name(&self, i: usize) -> &str {
        self.outline.all[i].name()
    }
    pub fn is_named(&self, i: usize) -> bool {
        self.outline.all[i].named
    }
    pub fn is_lost(&self, i: usize) -> bool {
        self.outline.all[i].lost
    }
    pub fn is_root(&self, i: usize) -> bool {
        self.outline.all[i].path.is_empty()
    }
    pub fn prefab(&self, i: usize) -> Option<&str> {
        self.outline.all[i].prefab.as_deref()
    }
    pub fn parent(&self, i: usize) -> Option<usize> {
        self.outline.all[i].parent
    }
    pub fn below(&self, i: usize) -> &[usize] {
        &self.below[i]
    }
    pub fn top(&self) -> &[usize] {
        &self.top
    }
    pub fn own(&self, i: usize) -> Option<ThingId> {
        self.outline.all[i].own()
    }
    pub fn part(&self, i: usize) -> Option<(ThingId, &str)> {
        self.outline.all[i].layers.first().map(|l| (l.id, l.part.as_str()))
    }
    pub fn source(&self, i: usize) -> Option<ThingId> {
        self.outline.all[i].layers.last().map(|l| l.id)
    }
    pub fn find(&self, id: ThingId, part: &str) -> Option<usize> {
        let same = |i: &usize| self.outline.all[*i].layers[0].part == part;
        self.places.get(&id)?.iter().copied().find(same)
    }
    pub fn at(&self, path: &str) -> Option<usize> {
        self.outline.at(path.strip_prefix('/').unwrap_or(path))
    }
    pub fn is_below(&self, i: usize, above: usize) -> bool {
        let mut next = self.parent(i);
        while let Some(at) = next.filter(|at| *at != above) {
            next = self.parent(at);
        }
        next.is_some()
    }
    pub fn instance(&self, i: usize) -> Option<usize> {
        let mut next = Some(i);
        while let Some(at) = next {
            if self.prefab(at).is_some() && self.own(at).is_some() {
                return Some(at);
            }
            next = self.parent(at);
        }
        None
    }
    pub fn along(&self, way: &[ThingId]) -> Option<usize> {
        let mut at: Option<usize> = None;
        for id in way {
            let made = |i: usize| self.outline.all[i].layers.iter().any(|l| l.id == *id && l.part.is_empty());
            let next = (0..self.len()).find(|i| made(*i) && at.is_none_or(|above| self.is_below(*i, above)));
            at = Some(next?);
        }
        at
    }
    pub fn way_to(&self, i: usize) -> Vec<ThingId> {
        let mut way = vec![];
        let mut next = Some(i);
        while let Some(at) = next {
            let entry = &self.outline.all[at];
            if entry.prefab.is_some() {
                way.extend(entry.layers.iter().find(|l| l.part.is_empty()).map(|l| l.id));
            }
            next = entry.parent.filter(|_| entry.own().is_none());
        }
        way.reverse();
        way
    }
    pub fn is_added(&self, i: usize) -> bool {
        self.own(i).is_some() && self.parent(i).is_some_and(|up| self.prefab(up).is_some() || self.own(up).is_none())
    }
    pub fn named(&self, from: usize, word: &str) -> Option<usize> {
        let path = resolve(&paths(&self.outline), &self.outline.all[from].path, word)?;
        self.outline.at(&path)
    }
    pub fn word(&self, from: usize, to: usize) -> String {
        let all = &self.outline.all;
        word_for(&paths(&self.outline), &all[from].path, &all[to].path, "", false)
    }
}
impl ObjectValues {
    pub fn get(&self, way: &str) -> Option<Value> {
        self.full.get(&parts(way))
    }
    pub fn has(&self, component: &str) -> bool {
        self.full.components.contains_key(component)
    }
    pub fn components(&self) -> &BTreeMap<String, Map<String, Value>> {
        &self.full.components
    }
    pub fn text(&self, component: &str, key: &str) -> Option<&str> {
        self.full.components.get(component)?.get(key)?.as_str()
    }
    pub fn own(&self) -> &Map<String, Value> {
        &self.full.own
    }
    pub fn is_active(&self) -> bool {
        self.full.own.get("active").is_none_or(|v| *v != false)
    }
}
fn parts(way: &str) -> Vec<String> {
    way.split('.').map(String::from).collect()
}

impl Project {
    pub fn object_values(&self, all: &Objects, i: usize) -> ObjectValues {
        ObjectValues { full: self.full(entry(all, i)) }
    }
    pub fn prefab_values(&self, all: &Objects, i: usize) -> Option<ObjectValues> {
        let inner = entry(all, i).layers.get(1..).filter(|l| !l.is_empty())?;
        Some(ObjectValues { full: self.full_of(inner) })
    }
    pub fn written_values(&self, all: &Objects, i: usize) -> ObjectValues {
        ObjectValues { full: self.full_of(entry(all, i).layers.get(..1).unwrap_or_default()) }
    }
    pub fn differs(&self, all: &Objects, i: usize) -> bool {
        let entry = entry(all, i);
        let Some(table) = entry.layers.first().filter(|_| entry.layers.len() > 1).and_then(|l| self.layer(l)) else {
            return false;
        };
        let is_instance = entry.own().is_some();
        let counts = |key: &String| match key.as_str() {
            "name" | "prefab" | "set" => false,
            "without" => true,
            key => !is_instance || !PLACE.contains(&key),
        };
        table.as_object().is_some_and(|t| t.keys().any(counts))
    }
    pub fn default_of(&self, way: &str) -> Option<Value> {
        usual(&self.components, &parts(way))
    }
    pub fn object_address(&self, all: &Objects, i: usize) -> String {
        let entry = entry(all, i);
        let twice = all.outline.all.iter().filter(|e| e.path == entry.path).count() > 1;
        let line = entry.own().filter(|_| twice).and_then(|id| self.stands_at(id));
        line.map_or_else(|| entry.shown().into(), |(file, line)| format!("{file}:{line}"))
    }
    pub(super) fn stage_objects(&self, stage: &Stage) -> Objects {
        let is_old = self.needs_upgrade(stage).is_some();
        let outline = if is_old { Outline { stage: stage.clone(), all: vec![] } } else { self.outline(stage) };
        Objects::new(outline, is_old)
    }
}
pub(super) fn entry(all: &Objects, i: usize) -> &Entry {
    &all.outline.all[i]
}

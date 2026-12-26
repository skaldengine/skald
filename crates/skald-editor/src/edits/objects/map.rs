use crate::{docs::WorldMap, editor::Editor};
use skald_core::world::{Entity, World};
use skald_edit::{Item, Kind, Objects, Origin, Project, ThingId, ThingKind};
use std::collections::{HashMap, VecDeque};

#[derive(Default)]
struct Sheet {
    root: Option<(ThingId, u32)>,
    list: Vec<ThingId>,
}
struct Finder<'p> {
    all: &'p Objects,
    sheets: HashMap<&'p str, Sheet>,
    left: HashMap<(ThingId, ThingId), VecDeque<usize>>,
}
impl<'p> Finder<'p> {
    fn new(p: &'p Project, all: &'p Objects) -> Self {
        let mut sheets: HashMap<&str, Sheet> = HashMap::new();
        for file in p.files() {
            let sheet = sheets.entry(file).or_default();
            for i in p.list(file) {
                match i.kind {
                    Kind::Thing(ThingKind::Object) => sheet.list.push(i.id),
                    Kind::Table if i.key == "root" => sheet.root = Some((i.id, i.line)),
                    _ => {}
                }
            }
        }
        let mut left: HashMap<(ThingId, ThingId), VecDeque<usize>> = HashMap::new();
        for i in 0..all.len() {
            if let (Some((outer, _)), Some(inner)) = (all.part(i), all.source(i)) {
                left.entry((outer, inner)).or_default().push_back(i);
            }
        }
        Self { all, sheets, left }
    }
    fn blocks(&self, o: &Origin) -> Vec<ThingId> {
        let Some(sheet) = self.sheets.get(&*o.file) else { return vec![] };
        let one = sheet.list.get(o.nr as usize).copied();
        match sheet.root {
            Some((root, line)) if line == o.line => vec![root],
            _ => one.into_iter().collect(),
        }
    }
    fn index(&mut self, e: &Entity) -> Option<usize> {
        let o = e.origin.as_ref()?;
        let top = o.root();
        if top.kind != ThingKind::Object {
            return None;
        }
        let outer = *self.blocks(top).first()?;
        if o.kind != ThingKind::Object {
            return self.all.find(outer, "");
        }
        let rootless = self.sheets.get(&*o.file).is_some_and(|s| s.root.is_none()) && o.line == 1 && o.nr == 0;
        let bare = Some(outer).filter(|_| rootless && o.within.is_some());
        for inner in bare.into_iter().chain(self.blocks(o)) {
            let Some(left) = self.left.get_mut(&(outer, inner)) else { continue };
            let called = left.iter().position(|i| self.all.path(*i) == e.name).unwrap_or(0);
            if let Some(i) = left.remove(called) {
                return Some(i);
            }
        }
        self.all.find(outer, "")
    }
}

impl Editor {
    pub fn map_objects(&mut self, w: &World) {
        let Some(all) = self.docs.p.objects(&self.docs.main()).filter(|all| !all.is_empty()) else { return };
        let p = &self.docs.p;
        let open = self.docs.way_in();
        let front = all.along(open);
        let inner = self.docs.inside.as_ref().and_then(|i| p.objects(&i.file));
        let mut finder = Finder::new(p, &all);
        let mut found: Vec<(u32, Item, Item, Vec<Item>)> = vec![];
        for e in &w.entities {
            let Some(i) = finder.index(e) else { continue };
            let (of, i) = match (&inner, front) {
                (Some(inner), Some(front)) if i == front || all.is_below(i, front) => {
                    let path = all.path(i)[all.path(front).len()..].trim_start_matches('/');
                    let Some(i) = inner.at(path) else { continue };
                    (inner, i)
                }
                (Some(_), _) => continue,
                (None, _) => (&all, i),
            };
            let whole = if of.own(i).is_some() || of.is_root(i) { Some(i) } else { of.instance(i) };
            let (Some(deep), Some(whole)) = (p.object_item(of, i), whole.and_then(|i| p.object_item(of, i))) else {
                continue;
            };
            let above = std::iter::successors(Some(i), |i| of.parent(*i));
            found.push((e.id, whole, deep, above.filter_map(|i| p.object_item(of, i)).collect()));
        }
        let map: &mut WorldMap = &mut self.docs.map;
        for (id, whole, deep, above) in found {
            map.item.insert(id, whole);
            map.deep.insert(id, deep);
            above.into_iter().for_each(|i| map.of.entry(i).or_default().push(id));
        }
    }
    pub fn deeper(&self, one: Option<Item>, id: Option<u32>) -> Option<Item> {
        let whole = one?;
        let Some(deep) = id.and_then(|id| self.docs.map.deep.get(&id)).copied() else { return one };
        let p = &self.docs.p;
        let (all, to) = p.object_at(deep)?;
        let Some((_, now)) = self.select.primary().and_then(|i| p.object_at(i)) else { return one };
        let (_, top) = p.object_at(whole)?;
        if now != top && !all.is_below(now, top) {
            return one;
        }
        let mut next = to;
        while next != now {
            match all.parent(next) {
                Some(up) if up == now => return p.object_item(&all, next),
                Some(up) => next = up,
                None => return one,
            }
        }
        Some(if to == now { deep } else { whole })
    }
}

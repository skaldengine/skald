use super::{
    Given, Grids, Hook, Kind, OwnLook, OwnMat, Owned, Shade, bit,
    kept::{self, Kept},
    picture::source,
    row_name,
};
use crate::{
    Instance, LandLook, View,
    res::{Resources, any as any_of, is_bare, is_rich},
    view::{I_CUT, I_MOVED, I_OWN, I_PIERCED},
};
use skald_work::gather;
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    sync::Arc,
};

const GRAIN: usize = 1024;

#[derive(Default)]
struct Past {
    materials: Arc<BTreeMap<String, Shade>>,
    things: HashMap<u32, Arc<Shade>>,
}
#[derive(Default)]
pub(crate) struct Table {
    at: (u64, f32),
    now: Past,
    before: Past,
    kept: Kept,
}
type When<'a> = (&'a Grids, usize);
type Key = (u32, usize, usize, usize);
#[derive(Default)]
pub(crate) struct Rows {
    pub data: Vec<[f32; 4]>,
    pub looks: [u32; 6],
    pub land: bool,
    pub strange: u128,
    lists: HashMap<Key, u32>,
    owned: HashMap<(u32, usize), Owned>,
    meshes: Arc<[Owned]>,
    plain: bool,
    past: HashMap<u32, Arc<Shade>>,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Seen {
    pub nrs: u128,
    pub bare: bool,
    pub rich: bool,
}
impl Seen {
    pub fn of(o: &Owned, whole: bool) -> Self {
        Self { nrs: o.nrs, bare: o.bare, rich: o.rich && (whole || o.reach > 0.0) }
    }
    pub fn and(self, o: Self) -> Self {
        Self { nrs: self.nrs | o.nrs, bare: self.bare | o.bare, rich: self.rich | o.rich }
    }
}

fn at<T>(p: &Option<Arc<T>>) -> usize {
    p.as_ref().map_or(0, |p| Arc::as_ptr(p) as usize)
}
fn worn<'a>(res: &'a Resources, i: &'a Instance) -> impl Iterator<Item = &'a String> + Clone {
    res.worn(&res.meshes[i.mesh as usize].material_names, i.paint.as_deref())
}
fn of(hook: Hook, l: &OwnLook) -> (Hook, &String, &Shade) {
    (hook, &l.shader, &l.values)
}
pub(crate) fn flags(o: Owned) -> u32 {
    if !o.any {
        return 0;
    }
    I_OWN | if o.reach > 0.0 { I_MOVED } else { 0 } | if o.holes { I_PIERCED | I_CUT } else { 0 }
}

impl Resources {
    pub(crate) fn trodden(&self, l: &LandLook) -> u128 {
        let own = l.grounds.iter().filter_map(|g| self.own.of(*self.material_ids.get(&g.material)?));
        own.fold(0, |all, m| all | bit(m.nr))
    }
    pub(crate) fn worn<'a>(
        &'a self,
        names: &'a [String],
        paint: Option<&'a BTreeMap<String, String>>,
    ) -> impl Iterator<Item = &'a String> + Clone {
        names.iter().map(move |n| match paint {
            Some(p) => p.get(n).filter(|n| self.material_ids.contains_key(*n)).unwrap_or(n),
            None => n,
        })
    }
    pub(crate) fn owned<'a>(&self, names: impl Iterator<Item = &'a String> + Clone) -> Owned {
        let mut o = Owned::default();
        if self.own.any() {
            let ids = names.filter_map(|n| self.material_ids.get(n));
            for (id, m) in ids.clone().filter_map(|id| Some((id, self.own.of(*id)?))) {
                o = Owned {
                    any: o.any | !(m.veil || m.sticker),
                    veil: o.veil | m.veil,
                    reach: o.reach.max(m.reach),
                    holes: o.holes | m.holes,
                    nrs: o.nrs | if m.veil || m.sticker { 0 } else { bit(m.nr) },
                    bare: o.bare | is_bare(&self.materials[*id as usize]),
                    rich: false,
                };
            }
            o.rich = o.any && ids.clone().any(|id| is_rich(&self.materials[*id as usize]));
        }
        o
    }
    fn of_mat(&self, m: &OwnMat, more: [Option<&Shade>; 2], g: When, out: &mut Vec<[f32; 4]>) -> u32 {
        self.own_rows(m.nr, [Some(&m.values), more[0], more[1]], g, out)
    }
    pub(super) fn own_rows(&self, nr: u32, all: [Option<&Shade>; 3], g: When, out: &mut Vec<[f32; 4]>) -> u32 {
        let first = out.len() as u32;
        let s = &self.own.shelf.shaders[nr as usize - 1];
        for v in &s.values {
            if v.kind == Kind::Grid {
                out.push(g.0.get(&v.name).map_or([0.0; 4], |r| r[g.1]));
                continue;
            }
            if v.kind == Kind::Picture {
                out.push(g.0.get(&row_name(source(&v.name, all))).map_or([0.0; 4], |r| r[g.1]));
                continue;
            }
            let given = all.into_iter().flatten().rev().filter_map(|s| s.get(&v.name));
            let mut row = None;
            for g in given {
                row = g.numbers(v).ok().map(|n| match g {
                    Given::Name(n) => self.picture(n),
                    Given::Laid(l) => self.picture(&l.set),
                    _ => n,
                });
                if row.is_some() {
                    break;
                }
            }
            let none = if v.kind == Kind::Image { [-1.0; 4] } else { v.default };
            out.push(row.unwrap_or(none));
        }
        first
    }
    fn picture(&self, name: &str) -> [f32; 4] {
        self.sets.get(name).map_or([-1.0; 4], |s| [s.ids[0] as f32, s.ids[1] as f32, s.ids[2] as f32, 0.0])
    }
}

impl Table {
    pub fn build(&mut self, res: &Resources, v: &View, things: &[Instance], grids: &Grids, n: u64) -> Rows {
        let any = res.own.any();
        let wet = v.water.list.iter().any(|w| !w.shader.is_empty());
        let looks = wet || !v.effects.looks.is_empty() || !v.bands.is_empty() || !v.ui_looks.is_empty();
        if !any && !looks && v.compute.is_empty() && v.screens.is_empty() {
            return Rows::default();
        }
        if self.at != (n, v.time) {
            self.before = std::mem::take(&mut self.now);
            self.at = (n, v.time);
        }
        self.now.materials = v.shades.clone();
        if v.cut {
            self.before = Past { materials: v.shades.clone(), things: HashMap::new() };
        }
        let mut out = Rows { data: vec![[0.0; 4]; res.own.mats().len().max(1)], ..Default::default() };
        out.land = v.land.as_ref().is_some_and(|l| res.trodden(l) != 0);
        for (id, name) in res.numbered() {
            let Some(m) = res.own.of(id) else { continue };
            let [now, then] = [&self.now, &self.before].map(|p| p.materials.get(name));
            let first = res.of_mat(m, [now, None], (grids, 0), &mut out.data);
            let old = if m.reach > 0.0 && (now != then || !grids.is_empty()) {
                res.of_mat(m, [then, None], (grids, 1), &mut out.data)
            } else {
                first
            };
            out.data[id as usize] = [m.nr as f32, first as f32, old as f32, m.reach];
        }
        if any {
            out.meshes = self.kept.of(res);
            out.plain = any_of(things, |i| i.paint.is_none() && kept::of(&out.meshes, i).any);
        }
        let len = if any { things.len() } else { 0 };
        let asking = gather(len, GRAIN, |r, out| out.extend(things[r].iter().filter(|i| kept::asks(i))));
        let mut last: Option<((u32, usize), Owned)> = None;
        for i in asking {
            let who = (i.mesh, at(&i.paint));
            let owned = match last {
                Some((w, o)) if w == who => o,
                _ if i.paint.is_none() => kept::of(&out.meshes, i),
                _ => *out.owned.entry(who).or_insert_with(|| res.owned(worn(res, i))),
            };
            last = Some((who, owned));
            let Some(s) = i.shade.as_ref().filter(|_| owned.any || owned.veil) else { continue };
            self.now.things.insert(i.id, s.clone());
            let past = self.before.things.get(&i.id).unwrap_or(s);
            out.past.insert(i.id, past.clone());
            let key = (i.mesh, at(&i.paint), Arc::as_ptr(s) as usize, Arc::as_ptr(past) as usize);
            if out.lists.contains_key(&key) {
                continue;
            }
            let rows: Vec<[f32; 4]> = worn(res, i)
                .map(|n| {
                    let Some(m) = res.material_ids.get(n).and_then(|id| res.own.of(*id)) else { return [0.0; 4] };
                    let first = res.of_mat(m, [self.now.materials.get(n), Some(s)], (grids, 0), &mut out.data);
                    let old = if m.reach > 0.0 {
                        res.of_mat(m, [self.before.materials.get(n), Some(past)], (grids, 1), &mut out.data)
                    } else {
                        first
                    };
                    [first as f32, old as f32, 0.0, 0.0]
                })
                .collect();
            out.lists.insert(key, out.data.len() as u32);
            out.data.extend(rows);
        }
        let rows = &mut out.data;
        out.looks = [
            res.own_looks(v.effects.looks.iter().map(|l| of(Hook::Particle, l)), grids, rows),
            res.own_looks(v.bands.iter().map(|l| of(Hook::Ribbon, l)), grids, rows),
            res.own_looks(v.compute.iter().map(|d| (Hook::Cell, &d.shader, &d.values)), grids, rows),
            res.own_looks(v.screens.iter().map(|s| of(s.hook(), &s.look)), grids, rows),
            res.own_waters(v, grids, rows),
            res.own_ui(v, grids, rows),
        ];
        for (k, s) in v.screens.iter().enumerate() {
            let at = out.looks[3] as usize + k;
            rows[at][3] = s.strength;
            let own = s.picture.and_then(|_| grids.get(&row_name(&s.name)));
            let shader = res.own.shelf.find(&s.look.shader);
            let (Some(own), Some((_, shader))) = (own, shader.filter(|_| rows[at][0] > 0.0)) else { continue };
            let first = rows[at][1] as usize;
            for (n, _) in shader.values.iter().enumerate().filter(|v| v.1.kind == Kind::Picture) {
                if rows[first + n] == own[0] {
                    rows[first + n] = [0.0; 4];
                }
            }
        }
        out
    }
}
impl Rows {
    pub fn shown(&self) -> bool {
        self.plain || self.owned.values().any(|o| o.any)
    }
    fn wears(&self, i: &Instance) -> Owned {
        match &i.paint {
            Some(_) => self.owned.get(&(i.mesh, at(&i.paint))).copied().unwrap_or_default(),
            None => kept::of(&self.meshes, i),
        }
    }
    pub fn owned(&self, i: &Instance) -> Owned {
        let o = self.wears(i);
        if o.nrs & self.strange == 0 { o } else { Owned::default() }
    }
    pub fn seen(&self, things: &[Instance], whole: bool) -> Seen {
        let of = |o: &Owned| Seen::of(o, whole);
        let painted = self.owned.values().fold(Seen::default(), |all, o| all.and(of(o)));
        if self.meshes.iter().all(|o| painted.and(of(o)) == painted) {
            return painted;
        }
        let bare = |i: &&Instance| i.paint.is_none();
        let one = |all: Seen, i: &Instance| all.and(of(&kept::of(&self.meshes, i)));
        let some = |r: Range<usize>, out: &mut Vec<Seen>| {
            out.push(things[r].iter().filter(bare).fold(Seen::default(), one));
        };
        gather(things.len(), GRAIN, some).into_iter().fold(painted, Seen::and)
    }
    pub fn list(&self, i: &Instance) -> u32 {
        let (Some(s), Some(p)) = (&i.shade, self.past.get(&i.id)) else { return 0 };
        let key = (i.mesh, at(&i.paint), Arc::as_ptr(s) as usize, Arc::as_ptr(p) as usize);
        self.lists.get(&key).copied().unwrap_or(0)
    }
}

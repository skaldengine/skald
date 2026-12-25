//! Die Werte aller eigenen Shader auf der Karte, jedes Bild neu: Es sind wenige, und Skripte ändern sie ständig.
//! Vorn steht je Material eine Zeile (Shader, erste Zeile seiner Werte jetzt und im letzten Bild, Weite), dahinter die
//! Werte und für Dinge mit eigenen Werten je Material eine Zeile. Gegenstück: `own_of` in shaders/own_api.slang
use super::{Given, Grids, Hook, Kind, OwnLook, OwnMat, Owned, Shade, picture::source, row_name};
use crate::{
    Instance, View,
    res::Resources,
    view::{I_CUT, I_MOVED, I_OWN, I_PIERCED},
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// Werte aus Skripten in einem Augenblick
#[derive(Default)]
struct Past {
    materials: Arc<BTreeMap<String, Shade>>,
    things: HashMap<u32, Arc<Shade>>,
}
/// Merkt sich das letzte Bild: Was sich verschiebt, hinterlässt sonst falsche Bewegung
#[derive(Default)]
pub(crate) struct Table {
    /// Nummer und Zeit des Bildes, zu dem `now` gehört
    at: (u64, f32),
    now: Past,
    before: Past,
}
/// Speicher und Bilder der Schritte, und ob der jetzige (0) oder der des letzten Bildes gemeint ist
type When<'a> = (&'a Grids, usize);
/// Netz, Umfärbung, Werte jetzt und davor
type Key = (u32, usize, usize, usize);
/// Die Tabelle eines Bildes
#[derive(Default)]
pub(crate) struct Rows {
    pub data: Vec<[f32; 4]>,
    /// Erste Zeile der Shader an Teilchen, an Bändern, in Rechenschritten, über dem Bild, auf Wasser und in der Oberfläche,
    /// siehe [`Resources::own_looks`]
    pub looks: [u32; 6],
    /// Die Landschaft im Bild hat einen Boden mit eigenem Shader
    pub land: bool,
    lists: HashMap<Key, u32>,
    owned: HashMap<(u32, usize), Owned>,
    /// Werte im letzten Bild
    past: HashMap<u32, Arc<Shade>>,
}

fn at<T>(p: &Option<Arc<T>>) -> usize {
    p.as_ref().map_or(0, |p| Arc::as_ptr(p) as usize)
}
/// Namen der Materialien, wie dieses Ding sie trägt
fn worn<'a>(res: &'a Resources, i: &'a Instance) -> impl Iterator<Item = &'a String> {
    res.worn(&res.meshes[i.mesh as usize].material_names, i.paint.as_deref())
}
fn of(hook: Hook, l: &OwnLook) -> (Hook, &String, &Shade) {
    (hook, &l.shader, &l.values)
}
/// Schalter eines Dings mit solchen Materialien
pub(crate) fn flags(o: Owned) -> u32 {
    if !o.any {
        return 0;
    }
    I_OWN | if o.reach > 0.0 { I_MOVED } else { 0 } | if o.holes { I_PIERCED | I_CUT } else { 0 }
}

impl Resources {
    /// Namen dieser Materialien, nachdem `paint` sie ersetzt hat
    pub(crate) fn worn<'a>(
        &'a self,
        names: &'a [String],
        paint: Option<&'a BTreeMap<String, String>>,
    ) -> impl Iterator<Item = &'a String> {
        names.iter().map(move |n| match paint {
            Some(p) => p.get(n).filter(|n| self.material_ids.contains_key(*n)).unwrap_or(n),
            None => n,
        })
    }
    /// Was an diesen Materialien eigen ist
    pub(crate) fn owned<'a>(&self, names: impl Iterator<Item = &'a String>) -> Owned {
        let mut o = Owned::default();
        if self.own.any() {
            for m in names.filter_map(|n| self.own.of(*self.material_ids.get(n)?)) {
                o = Owned {
                    any: o.any | !(m.veil || m.sticker),
                    veil: o.veil | m.veil,
                    reach: o.reach.max(m.reach),
                    holes: o.holes | m.holes,
                };
            }
        }
        o
    }
    /// Zeilen eines Materials: Vorgabe, dann `materials.toml`, dann Skripte, das Spätere gilt
    fn of_mat(&self, m: &OwnMat, more: [Option<&Shade>; 2], g: When, out: &mut Vec<[f32; 4]>) -> u32 {
        self.own_rows(m.nr, [Some(&m.values), more[0], more[1]], g, out)
    }
    /// Die Werte des Shaders `nr` anhängen, das Spätere gilt. Rückgabe: ihre erste Zeile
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
            // Was nicht passt, haben Datei und Skript schon gemeldet
            let mut row = None;
            for g in given {
                row = g.numbers(v).ok().map(|n| match g {
                    Given::Name(n) => self.picture(n),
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
    /// Nummern eines Textursatzes. Solange er fehlt, ist er weiß
    fn picture(&self, name: &str) -> [f32; 4] {
        self.sets.get(name).map_or([-1.0; 4], |s| [s.ids[0] as f32, s.ids[1] as f32, s.ids[2] as f32, 0.0])
    }
}

impl Table {
    /// Zeilen für dieses Bild, das `n`-te. Leer, wenn nichts darin einen eigenen Shader hat
    pub fn build(&mut self, res: &Resources, v: &View, things: &[Instance], grids: &Grids, n: u64) -> Rows {
        let any = res.own.any();
        let wet = v.water.list.iter().any(|w| !w.shader.is_empty());
        let looks = wet || !v.effects.looks.is_empty() || !v.bands.is_empty() || !v.ui_looks.is_empty();
        if !any && !looks && v.compute.is_empty() && v.screens.is_empty() {
            return Rows::default();
        }
        // Mehrere Ansichten desselben Augenblicks teilen sich dasselbe letzte Bild. Steht nur die Zeit still, geht es
        // trotzdem weiter: Sonst bewegte sich in einer Pause für immer, was sich zuletzt bewegt hat
        if self.at != (n, v.time) {
            self.before = std::mem::take(&mut self.now);
            self.at = (n, v.time);
        }
        self.now.materials = v.shades.clone();
        if v.cut {
            self.before = Past { materials: v.shades.clone(), things: HashMap::new() };
        }
        let mut out = Rows { data: vec![[0.0; 4]; res.own.mats().len().max(1)], ..Default::default() };
        let own = |g: &crate::GroundLook| res.material_ids.get(&g.material).is_some_and(|i| res.own.of(*i).is_some());
        out.land = v.land.as_ref().is_some_and(|l| l.grounds.iter().any(own));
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
        // Gleiche Dinge stehen meist hintereinander, das spart das Nachschlagen
        let mut last: Option<((u32, usize), Owned)> = None;
        for i in things.iter().filter(|_| any) {
            let who = (i.mesh, at(&i.paint));
            let owned = match last {
                Some((w, o)) if w == who => o,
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
        // Schritte über das Bild bekommen ihre Stärke auf einem anderen Weg, die Beleuchtung hier
        for (k, s) in v.screens.iter().enumerate() {
            let at = out.looks[3] as usize + k;
            rows[at][3] = s.strength;
            // Das eigene Bild ist beim Schreiben im falschen Zustand zum Lesen, dafür gibt es `old`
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
    /// Trägt eins der Dinge so ein Material?
    pub fn shown(&self) -> bool {
        self.owned.values().any(|o| o.any)
    }
    pub fn owned(&self, i: &Instance) -> Owned {
        self.owned.get(&(i.mesh, at(&i.paint))).copied().unwrap_or_default()
    }
    /// Zeile der eigenen Werte dieses Dings, 0 = keine
    pub fn list(&self, i: &Instance) -> u32 {
        let (Some(s), Some(p)) = (&i.shade, self.past.get(&i.id)) else { return 0 };
        let key = (i.mesh, at(&i.paint), Arc::as_ptr(s) as usize, Arc::as_ptr(p) as usize);
        self.lists.get(&key).copied().unwrap_or(0)
    }
}

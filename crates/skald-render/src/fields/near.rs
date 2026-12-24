//! Kopien, die Strahlen treffen können: nur die nahen, denn ferne werfen keinen sichtbaren Schatten. Blockweise, die
//! nächsten zuerst. Gesucht wird erst wieder, wenn sich die Kamera ein Stück bewegt hat, und jeder Block wählt seine Teile
//! nur neu, wenn er an der Reihe ist oder die Kamera es eilig hat.
use super::{
    meadow,
    patch::{Patch, Sort},
    shelf::Shelf,
};
use crate::{
    View,
    frame::{Look, Rays, mark},
    gpu_types::InstanceGpu,
    own::{self, Owned},
    res::{GpuMesh, Resources},
};
use glam::Vec3;
use skald_gpu::{Buffer, Cmd};
use skald_work::each_with;
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

/// So viele nahe Kopien kommen höchstens in die Raytracing-Welt
const MOST: usize = 24_000;
/// In so vielen Blöcken
const MOST_PATCHES: usize = 4096;
/// So viele nahe Kopien hat ein neuer Block vermutlich
const GUESS: usize = 24;
/// So weit darf sich die Kamera bewegen, bis neu gesucht wird
const STEP: f32 = 1.0;
/// So viel weiter reicht jeder Block, weil er nicht in jedem Bild nachsieht
pub(super) const SLACK: f32 = 2.0;
/// Jeder Block ist in so vielen Bildern einmal an der Reihe
const TURNS: u64 = 8;
/// Nach so vielen Bildern ohne diese Kamera können ihre Teile weg sein, siehe `res/stream/flow.rs`
const PAUSE: u64 = 6;

/// Ein Feld und seine Netze
struct Known {
    field: u64,
    meshes: Vec<Option<u32>>,
    own: Vec<Owned>,
    sign: u64,
    /// Geht Strahlen etwas an
    hit: bool,
}
#[derive(Default)]
pub struct Near {
    /// Eindeutig, sobald es etwas zu tun gibt
    id: u64,
    /// Hier wurde zuletzt gesucht
    at: Vec3,
    known: Vec<Known>,
    /// Dasselbe für die Pflanzen einer Landschaft, und der Stand ihrer Stücke, für den gesucht wurde
    plants: Option<(Arc<Vec<meadow::Sort>>, Known)>,
    age: u64,
    moves: u64,
    /// Fassung jedes Felds, die in den Blöcken steckt
    versions: Vec<(u64, u64)>,
    patches: Vec<Patch>,
    shelf: Shelf,
    /// Bild, in dem diese Kamera zuletzt dran war, und wie oft sie es war
    last: u64,
    beat: u64,
    /// Kugeln um die durchsichtigen davon
    pub(crate) balls: Vec<(Vec3, f32)>,
    /// So weit reichte der Platz bei der letzten Suche, und was davon schon gilt, siehe [`Self::sight`]
    ends: [f32; 2],
}
/// Weiter hat noch niemand gesucht (m)
const ALL: f32 = 1e5;
impl Near {
    /// So weit finden Strahlen Pflanzen (m). Danach färbt das Bild ferner Bäume seine Schatten selbst. Die Grenze wandert
    /// langsam, sonst sähe man sie springen
    pub fn sight(&self) -> f32 {
        if self.ends[1] > 0.0 { self.ends[1] } else { ALL }
    }
    /// `exact`: Das Bild steht für sich allein und darf nicht davon abhängen, was vorher war
    pub fn refresh(&mut self, res: &mut Resources, v: &View, n: u64, exact: bool) {
        self.balls.clear();
        if v.fields.is_empty() && v.growth.is_none() && self.patches.is_empty() {
            return;
        }
        if self.id == 0 {
            self.id = super::next();
        }
        let mut news = self.learn(res, v);
        let soil = v.growth.as_ref().map(|g| (g, g.soil()));
        let age = soil.as_ref().map_or(0, |s| s.1.age());
        news |= age != self.age;
        self.age = age;
        let Self { known, plants, patches, shelf, .. } = self;
        let mut sorts: Vec<Sort> = v
            .fields
            .iter()
            .zip(known.iter())
            .filter(|(_, k)| k.hit)
            .map(|(f, k)| Sort::new(f, (&k.meshes, &k.own), k.sign, v))
            .collect();
        // Danach die Stücke einer Landschaft: Jedes ist wie ein kleines Feld
        if let (Some((g, soil)), Some((_, k))) = (&soil, plants.as_ref().filter(|p| p.1.hit)) {
            let beds = soil.beds().values().filter(|b| b.rt && b.ripe);
            sorts.extend(beds.map(|b| Sort::plants(b, g, (&k.meshes, &k.own), k.sign, v)));
        }
        let look = Look::new(res, v.cam.pos);
        let moved = self.at.distance(look.eye);
        if news || moved >= STEP || exact && moved > 0.0 {
            self.at = look.eye;
            self.ends[0] = search(patches, shelf, &sorts, &look);
        }
        renew(patches, &sorts, &self.versions);
        self.versions.clear();
        self.versions.extend(sorts.iter().filter_map(|s| s.field).map(|f| (f.key, f.version)));
        let pause = n > self.last + PAUSE;
        (self.last, self.beat) = (n, self.beat + 1);
        let beat = self.beat;
        each_with(patches, 8, |_, p| {
            let s = &sorts[p.sort as usize];
            let turn = (beat + p.sort as u64 + p.block as u64).is_multiple_of(TURNS);
            p.asks = turn || exact;
            if pause || p.is_due(s, &look, turn, exact) {
                p.fill(s, &look);
                p.asks = true;
            }
        });
        // Mehr als erlaubt: Die fernsten gehen
        let mut sum = 0;
        let full = patches.iter().position(|p| {
            sum += p.count;
            sum > MOST
        });
        if let Some(k) = full {
            let s = &sorts[patches[k].sort as usize];
            self.ends[0] = self.ends[0].min(away(&look, &s.blocks[patches[k].block as usize]));
            patches.drain(k..).for_each(|p| shelf.give(p.seat));
        }
        // Bäume einer Landschaft haben für Strahlen eine eigene Grenze
        let trees = v.growth.iter().flat_map(|g| {
            let tall = g.sorts.iter().filter(|s| s.rt && s.wind && !s.grass);
            tall.map(move |s| s.far * g.limit[2])
        });
        let to = self.ends[0].min(trees.reduce(f32::max).unwrap_or(ALL));
        let now = &mut self.ends[1];
        *now = if exact || *now <= 0.0 { to } else { *now + (to.min(*now * 1.5) - *now) * 0.05 };
        patches.iter_mut().filter(|p| p.dirty).for_each(|p| p.sit(shelf));
        if shelf.is_loose() {
            *shelf = Shelf::default();
            for p in patches.iter_mut() {
                (p.seat, p.dirty) = (None, true);
                p.sit(shelf);
            }
        }
        for p in patches.iter() {
            self.balls.extend_from_slice(&p.balls);
            mark(res, &p.used, if p.asks { &p.wants } else { &[] }, n);
        }
    }
    /// Netze der Felder nachschlagen, wenn welche kamen oder gingen
    fn learn(&mut self, res: &Resources, v: &View) -> bool {
        let same =
            self.known.len() == v.fields.len() && self.known.iter().zip(&v.fields).all(|(k, f)| k.field == f.key);
        let plants = match (&self.plants, &v.growth) {
            (Some((old, _)), Some(g)) => Arc::ptr_eq(old, &g.sorts),
            (old, new) => old.is_none() && new.is_none(),
        };
        if same && plants && self.moves == res.moves() {
            return false;
        }
        self.moves = res.moves();
        self.known = v.fields.iter().map(|f| known(f.key, &mut f.looks.models.iter(), f.looks.rt, res)).collect();
        self.plants = v.growth.as_ref().map(|g| {
            let rt = g.sorts.iter().any(|s| s.rt);
            (g.sorts.clone(), known(0, &mut g.sorts.iter().map(|s| &s.model), rt, res))
        });
        true
    }
    /// So viele Zeilen brauchen die Kopien
    pub fn end(&self) -> u32 {
        self.shelf.end()
    }
    pub fn id(&self) -> u64 {
        self.id
    }
    /// Was sich geändert hat, in die Tabelle ab Zeile `first`. `all`: Dort liegt noch nichts davon
    pub fn upload(&mut self, cmd: &Cmd, table: &Buffer, first: u32, all: bool) {
        for p in self.patches.iter_mut().filter(|p| p.dirty || all) {
            if let Some(s) = p.seat {
                cmd.upload(table, (first + s.at) as u64 * size_of::<InstanceGpu>() as u64, &p.rows);
            }
            p.dirty = false;
        }
    }
    /// Alle Einträge für die Strahlen
    pub fn rays(&self, first: u32, out: &mut Rays) {
        out.all.reserve(self.patches.iter().map(|p| p.rays.all.len()).sum());
        for p in &self.patches {
            if let Some(s) = p.seat {
                out.add(&p.rays, first + s.at);
            }
        }
    }
}
fn known(field: u64, models: &mut dyn Iterator<Item = &String>, rt: bool, res: &Resources) -> Known {
    let meshes: Vec<Option<u32>> = models.map(|m| res.mesh_ids.get(m).copied()).collect();
    let of = |i: &Option<u32>| i.map(|i| res.owned(res.meshes[i as usize].material_names.iter())).unwrap_or_default();
    let own: Vec<Owned> = meshes.iter().map(of).collect();
    let mut h = DefaultHasher::new();
    own.iter().for_each(|o| own::flags(*o).hash(&mut h));
    for i in &meshes {
        let about = |m: &GpuMesh| (m.key, m.clear.kinds, m.clear.mixed, m.gpu.materials);
        i.map(|i| (i, about(&res.meshes[i as usize]))).hash(&mut h);
    }
    let hit = rt || meshes.iter().flatten().any(|i| res.meshes[*i as usize].clear.kinds != 0);
    Known { field, meshes, own, sign: h.finish(), hit }
}
fn away(l: &Look, ball: &[f32; 4]) -> f32 {
    l.eye.distance(Vec3::from_slice(ball)) - ball[3]
}
/// Die nächsten Blöcke aller Felder. Was schon da war, behält seine Zeilen. Rückgabe: Bis hierhin reichte der Platz
fn search(patches: &mut Vec<Patch>, shelf: &mut Shelf, sorts: &[Sort], l: &Look) -> f32 {
    let mut found: Vec<(f32, u32, u32)> = vec![];
    for (k, s) in sorts.iter().enumerate() {
        let size = s.size(l);
        let far = if s.far > 0.0 { s.far + SLACK } else { f32::MAX };
        if size <= 0.0 || s.all.is_some_and(|b| l.eye.distance(Vec3::from_slice(&b)) - b[3] > far) {
            continue;
        }
        for (n, (b, most)) in s.blocks.iter().zip(s.most).enumerate() {
            let d = away(l, b);
            if d < far && d < reach(most * size) + SLACK {
                found.push((d, k as u32, n as u32));
            }
        }
    }
    found.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut old: HashMap<(u64, u32), Patch> = patches.drain(..).map(|p| ((p.field, p.block), p)).collect();
    let (mut sum, mut end) = (0, found.get(MOST_PATCHES).map_or(ALL, |f| f.0));
    for (d, sort, block) in found.into_iter().take(MOST_PATCHES) {
        if sum >= MOST {
            end = d;
            break;
        }
        let s = &sorts[sort as usize];
        let p = match old.remove(&(s.key, block)) {
            Some(mut p) => {
                p.fresh |= p.sign != s.sign;
                (p.sort, p.sign) = (sort, s.sign);
                p
            }
            None => Patch::new(s, sort, block),
        };
        sum += if p.fresh { GUESS } else { p.count };
        patches.push(p);
    }
    // In fester Reihenfolge, damit jeder Lauf dieselben Plätze vergibt
    let mut empty: Vec<_> = old.into_values().filter_map(|p| p.seat).collect();
    empty.sort_unstable_by_key(|s| s.at);
    empty.into_iter().for_each(|s| shelf.give(Some(s)));
    end
}
/// Blöcke, in denen seither Kopien verschwanden oder wiederkamen
fn renew(patches: &mut [Patch], sorts: &[Sort], versions: &[(u64, u64)]) {
    for (k, s) in sorts.iter().enumerate() {
        let Some(field) = s.field else { break };
        let key = field.key;
        let old = versions.get(k).filter(|x| x.0 == key).or_else(|| versions.iter().find(|x| x.0 == key));
        let Some((_, old)) = old.filter(|x| x.1 != field.version) else { continue };
        let blocks = field.since(*old);
        let other = |p: &Patch| blocks.as_ref().is_none_or(|b| b.binary_search(&p.block).is_ok());
        patches.iter_mut().filter(|p| p.sort == k as u32 && other(p)).for_each(|p| p.fresh = true);
    }
}
/// Ab hier ist der Schatten eines so großen Dings kaum drei Pixel breit
pub(super) fn reach(radius: f32) -> f32 {
    radius / 0.004 + 4.0
}

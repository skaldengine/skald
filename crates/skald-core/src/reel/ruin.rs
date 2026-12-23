//! Zerbrochenes im Band: ab wann es Stücke waren, welche davon zusammenhingen und wo die Klumpen lagen.
use super::{
    RATE,
    keys::{Keys, Lay},
    slit::Slits,
};
use crate::world::{Lie, Wreck};
use glam::Vec3;
use skald_asset::shatter::Shards;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

/// Ein Ding von seinem ersten Riss, bis es geflickt oder fort ist
pub(super) struct Ruin {
    shards: Arc<Shards>,
    model: String,
    scale: Vec3,
    /// `None`: Es war schon vor der Aufnahme zerbrochen
    born: Option<f32>,
    gone: Option<f32>,
    /// Klumpen jedes Stücks, ein Eintrag je Riss
    parts: VecDeque<(f32, Box<[u32]>)>,
    open: Slits,
    lumps: Vec<Clod>,
}
#[derive(Default)]
struct Clod {
    keys: Keys,
    /// Seit wann es verschwindet
    fades: Option<f32>,
}
impl Ruin {
    fn new(w: &Wreck, born: Option<f32>) -> Self {
        Self {
            shards: w.shards.clone(),
            model: w.model.clone(),
            scale: w.scale,
            born,
            gone: None,
            parts: VecDeque::new(),
            open: Slits::default(),
            lumps: vec![],
        }
    }
    fn record(&mut self, now: f32, w: &Wreck) {
        if self.parts.back().is_none_or(|p| !p.1.iter().copied().eq(w.parts())) {
            self.parts.push_back((now, w.parts().collect()));
        }
        self.open.add(now, w.open());
        self.lumps.resize_with(w.lumps(), Clod::default);
        for (c, l) in self.lumps.iter_mut().zip(w.lies()) {
            let Some(((pos, rot), fading)) = l else { continue };
            c.fades = fading.map(|f| now - f);
            c.keys.add(now, Lay { pos, rot, scale: Vec3::ONE, visible: true });
        }
    }
    fn there(&self, t: f32) -> bool {
        self.born.is_none_or(|b| t >= b - 0.5 / RATE) && self.gone.is_none_or(|g| t < g)
    }
    fn at(&self, t: f32, was: Option<&Wreck>) -> Option<Wreck> {
        let k = self.parts.partition_point(|p| p.0 <= t);
        let parts = &self.parts.get(k.saturating_sub(1))?.1;
        let lie = |c: &Clod| {
            let l = c.keys.at(t)?;
            let at: Lie = (l.pos, l.rot);
            Some((at, c.fades.map(|f| t - f).filter(|f| *f > 0.0)))
        };
        let (open, lies) = (self.open.at(t), self.lumps.iter().map(lie));
        Some(Wreck::once(&self.shards, &self.model, self.scale, parts, open, lies, was))
    }
}
/// Alles Zerbrochene, nach Nummer des Dings. Geflicktes kann ein zweites Mal brechen
#[derive(Default)]
pub(super) struct Ruins(BTreeMap<u32, Vec<Ruin>>);
impl Ruins {
    /// `first`: Die Aufnahme beginnt gerade erst
    pub fn record(&mut self, now: f32, first: bool, old: f32, list: &BTreeMap<u32, Wreck>) {
        for (id, all) in &mut self.0 {
            if !list.contains_key(id)
                && let Some(r) = all.last_mut()
            {
                r.gone.get_or_insert(now);
            }
        }
        for (id, w) in list {
            let all = self.0.entry(*id).or_default();
            if all.last().is_none_or(|r| r.gone.is_some() || r.lumps.len() > w.lumps()) {
                if let Some(r) = all.last_mut() {
                    r.gone.get_or_insert(now);
                }
                all.push(Ruin::new(w, (!first).then_some(now)));
            }
            all.last_mut().unwrap().record(now, w);
        }
        self.0.retain(|_, all| {
            all.retain_mut(|r| {
                while r.parts.get(1).is_some_and(|p| p.0 < old) {
                    r.parts.pop_front();
                }
                r.open.forget(old);
                r.lumps.iter_mut().for_each(|c| c.keys.forget(old));
                r.gone.is_none_or(|g| g > old)
            });
            !all.is_empty()
        });
    }
    /// Alles, was zur Zeit `t` in Stücken lag
    pub fn at(&self, t: f32, was: &BTreeMap<u32, Wreck>) -> BTreeMap<u32, Wreck> {
        let one = |(id, all): (&u32, &Vec<Ruin>)| {
            let r = all.iter().find(|r| r.there(t))?;
            Some((*id, r.at(t, was.get(id))?))
        };
        self.0.iter().filter_map(one).collect()
    }
    /// Was nach `t` geschah, geschah doch nicht
    pub fn undo(&mut self, t: f32) {
        self.0.retain(|_, all| {
            all.retain_mut(|r| {
                while r.parts.back().is_some_and(|p| p.0 > t) {
                    r.parts.pop_back();
                }
                r.open.undo(t);
                for c in &mut r.lumps {
                    c.keys.undo(t);
                    c.fades = c.fades.filter(|f| *f <= t);
                }
                while r.lumps.last().is_some_and(|c| c.keys.is_empty()) {
                    r.lumps.pop();
                }
                r.gone = r.gone.filter(|g| *g <= t);
                r.born.is_none_or(|b| b <= t) && !r.parts.is_empty()
            });
            !all.is_empty()
        });
    }
    pub fn bytes(&self) -> usize {
        let one = |r: &Ruin| {
            let parts: usize = r.parts.iter().map(|p| size_of_val(&*p.1)).sum();
            size_of::<Ruin>()
                + parts
                + r.open.bytes()
                + r.lumps.iter().map(|c| size_of::<Clod>() + c.keys.bytes()).sum::<usize>()
        };
        self.0.values().flatten().map(one).sum()
    }
}

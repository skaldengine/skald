mod again;
mod bank;
mod beside;
mod beyond;
mod cache;
mod carpet;
mod grid;
mod height;
mod lay;
mod make;
mod maps;
mod paint;
mod scout;
#[cfg(test)]
pub(crate) mod tests;
mod trail;

pub(crate) use bank::SPREAD;
pub use bank::lean;
pub use carpet::Carpet;
pub use height::Use;
pub use paint::Paint;

use crate::{
    desc::{LandDesc, VolumeDesc, VolumeKind},
    field::Field,
    line::Line,
    mask::{Facts, Known, Maps, Mask, Setting},
    shape::{Form, Lake},
    spread::Spread,
    volume::Volume,
};
use anyhow::Result;
use glam::Vec2;
use std::collections::BTreeMap;

pub struct Sources<'a> {
    pub read: &'a (dyn Fn(&str) -> Result<Vec<u8>> + Sync),
    pub keep: Option<&'a dyn Keep>,
}
pub trait Keep: Sync {
    fn get(&self, name: &str) -> Option<Vec<u8>>;
    fn put(&self, name: &str, data: &[u8]);
}
impl Land {
    pub fn files(&self) -> Vec<String> {
        [cache::file(self.hash)].into_iter().chain(self.kept.iter().cloned()).collect()
    }
    pub fn bytes(&self) -> usize {
        let m = &self.maps;
        let all = [&self.field, &m.moist, &m.light, &m.curve, &m.cover].into_iter();
        let more = [&self.shore, &self.far, &m.beyond].into_iter().flatten().chain(m.foot.get());
        all.chain(more).map(|f| f.v.len() * size_of::<f32>()).sum()
    }
}
#[derive(Clone)]
pub struct Land {
    pub desc: LandDesc,
    pub hash: u64,
    pub field: Field,
    pub maps: Maps,
    pub shore: Option<Field>,
    pub far: Option<Field>,
    pub lakes: Vec<Lake>,
    pub lines: Vec<Line>,
    early: Vec<Form>,
    late: Vec<Form>,
    grounds: Vec<Mask>,
    regions: Vec<Mask>,
    pub volumes: Vec<Volume>,
    kept: Vec<String>,
    roads: usize,
    laid: Spread,
    rests: Spread,
    streams: Spread,
    near: Vec<(f32, Spread)>,
    verge: f32,
    print: u64,
    prints: Vec<u64>,
    pub again: usize,
    runs: BTreeMap<String, trail::Runs>,
    ahead: String,
    pub notes: Vec<String>,
    pub took: Vec<(String, f32)>,
}
impl Land {
    pub fn setting(&self) -> Setting<'_> {
        Setting {
            lines: &self.lines,
            lakes: self.shore.as_ref(),
            sea: self.desc.sea,
            field: Some(&self.field),
            far: self.far.as_ref(),
            maps: Some(&self.maps),
            volumes: &self.volumes,
        }
    }
    pub fn lake_names(&self) -> Vec<String> {
        self.lakes.iter().map(|l| l.name.clone()).collect()
    }
    pub fn mask(&self, w: &crate::desc::Where, seed: u32) -> Result<Mask> {
        if w.near.contains_key("cliff") || w.away.contains_key("cliff") {
            self.find_feet();
        }
        let (lakes, volumes) = (self.lake_names(), self.caves());
        let known = Known { lines: &self.lines, lakes: &lakes, volumes: Some(&volumes) };
        Mask::new(w, &known, self.desc.seed.wrapping_add(seed))
    }
    fn caves(&self) -> Vec<String> {
        let name = |v: &VolumeDesc| match (v.kind, v.name.as_str()) {
            (VolumeKind::Cave, "") => "cave".into(),
            (VolumeKind::Cave, n) => n.into(),
            _ => String::new(),
        };
        self.desc.volume.iter().filter(|v| !v.off).map(name).collect()
    }
    pub fn covers(&self, p: Vec2) -> bool {
        p.abs().max_element() <= self.desc.size * 0.5
    }
    pub fn canopy(&self, p: Vec2) -> f32 {
        self.maps.wood(p)
    }
    pub fn line(&self, name: &str) -> Option<&Line> {
        self.lines.iter().find(|l| l.name == name)
    }
    pub fn water(&self, p: Vec2) -> Option<f32> {
        let mut top = self.lake_at(p).map(|l| l.level);
        for l in self.streams.at(p).iter().map(|i| &self.lines[*i as usize]) {
            if let Some(n) = l.way.within(p, l.widest * 0.5) {
                let s = l.way.at(n.s);
                if n.away <= s.width * 0.5 {
                    top = Some(top.map_or(s.pos.y, |t: f32| t.max(s.pos.y)));
                }
            }
        }
        match (top, self.desc.sea) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        }
    }
    pub fn lake_at(&self, p: Vec2) -> Option<&Lake> {
        let s = self.shore.as_ref()?;
        if !s.covers(p) || s.linear(p) > 0.0 {
            return None;
        }
        lake_near(&self.lakes, p)
    }
    pub fn regions(&self, p: Vec2) -> impl Iterator<Item = (usize, f32)> + '_ {
        let s = self.setting();
        let f = self.facts(p);
        self.regions.iter().enumerate().map(move |(i, m)| (i, m.weight(p, &f, &s))).filter(|r| r.1 > 0.0)
    }
    pub fn facts(&self, p: Vec2) -> Facts {
        let h = |x: f32, y: f32| self.height(p + Vec2::new(x, y), 0.5, Use::Walk);
        let g = Vec2::new(h(0.5, 0.0) - h(-0.5, 0.0), h(0.0, 0.5) - h(0.0, -0.5));
        self.setting().facts_on(p, h(0.0, 0.0), g)
    }
}
pub(crate) fn lake_near(all: &[Lake], p: Vec2) -> Option<&Lake> {
    let has = |l: &&Lake| p.cmpge(l.lo - 12.0).all() && p.cmple(l.hi + 12.0).all();
    all.iter().filter(has).min_by(|a, b| a.area.total_cmp(&b.area))
}

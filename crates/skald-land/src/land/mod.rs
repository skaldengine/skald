//! Ein Land aus seiner Beschreibung: erst alles, was das ganze Gebiet auf einmal braucht (auf einem Raster, wird
//! aufgehoben), dann ist jede Stelle für sich berechenbar, so fein man will.
mod bank;
mod beyond;
mod cache;
mod carpet;
mod grid;
mod height;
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
    volume::Volume,
};
use anyhow::Result;
use glam::Vec2;
use std::collections::BTreeMap;

/// Woher ein Land seine Dateien bekommt und wo es Zwischenstände ablegt
pub struct Sources<'a> {
    /// Dateien aus dem Ordner `lands/`
    pub read: &'a (dyn Fn(&str) -> Result<Vec<u8>> + Sync),
    /// Fertig gerechnete Länder, `None` = nichts aufheben
    pub keep: Option<&'a dyn Keep>,
}
/// Ein Fach für Zwischenstände. Geht dabei etwas schief, wird eben neu gerechnet
pub trait Keep: Sync {
    fn get(&self, name: &str) -> Option<Vec<u8>>;
    fn put(&self, name: &str, data: &[u8]);
}
impl Land {
    /// Namen, unter denen das fertig gerechnete Raster und die gefundenen Wege liegen
    pub fn files(&self) -> Vec<String> {
        [cache::file(self.hash)].into_iter().chain(self.kept.iter().cloned()).collect()
    }
    /// So viel Speicher belegen seine Raster
    pub fn bytes(&self) -> usize {
        let m = &self.maps;
        let all = [&self.field, &m.moist, &m.light, &m.curve, &m.cover].into_iter();
        let more = [&self.shore, &self.far, &m.beyond].into_iter().flatten().chain(m.foot.get());
        all.chain(more).map(|f| f.v.len() * size_of::<f32>()).sum()
    }
}
pub struct Land {
    pub desc: LandDesc,
    /// Ändert sich, sobald sich die Form ändert
    pub hash: u64,
    /// Höhe nach der letzten Schicht, die das ganze Land braucht
    pub field: Field,
    pub maps: Maps,
    /// Abstand zum Ufer des nächsten Sees, innen negativ
    pub shore: Option<Field>,
    /// Fortsetzung bis zum Horizont, wenn der Regen dort auch fallen muss
    pub far: Option<Field>,
    pub lakes: Vec<Lake>,
    /// Erst die der Datei in ihrer Reihenfolge, dann die Flüsse
    pub lines: Vec<Line>,
    /// Schichten vor dem Raster: Außerhalb des Landes gelten sie weiter
    early: Vec<Form>,
    late: Vec<Form>,
    grounds: Vec<Mask>,
    regions: Vec<Mask>,
    pub volumes: Vec<Volume>,
    /// Dateien der Straßen, die sich ihren Weg gesucht haben
    kept: Vec<String>,
    /// Was sie fanden, und die Datei mit denen, die vor dem Boden feststanden, siehe `scout.rs`
    runs: BTreeMap<String, trail::Runs>,
    ahead: String,
    /// Was beim Rechnen auffiel, für `skald land describe` und `skald inspect`
    pub notes: Vec<String>,
    /// Sekunden je Schicht, als es zuletzt ausgerechnet wurde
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
    /// Eine Bedingung, die sich auf dieses Land bezieht
    pub fn mask(&self, w: &crate::desc::Where, seed: u32) -> Result<Mask> {
        if w.near.contains_key("cliff") || w.away.contains_key("cliff") {
            self.find_feet();
        }
        let (lakes, volumes) = (self.lake_names(), self.caves());
        let known = Known { lines: &self.lines, lakes: &lakes, volumes: Some(&volumes) };
        Mask::new(w, &known, self.desc.seed.wrapping_add(seed))
    }
    /// Zu jedem Körper sein Name, wenn er eine Höhle ist, sonst nichts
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
    /// Wie dicht der Wald steht, auch für den Blick in die Ferne
    pub fn canopy(&self, p: Vec2) -> f32 {
        self.maps.wood(p)
    }
    /// Linie nach Namen
    pub fn line(&self, name: &str) -> Option<&Line> {
        self.lines.iter().find(|l| l.name == name)
    }
    /// Wasserfläche an dieser Stelle, egal ob der Boden darunter oder darüber liegt
    pub fn water(&self, p: Vec2) -> Option<f32> {
        let mut top = self.lake_at(p).map(|l| l.level);
        for l in self.lines.iter().filter(|l| l.river.is_some()) {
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
    /// Gegenden an dieser Stelle mit ihrem Anteil
    pub fn regions(&self, p: Vec2) -> impl Iterator<Item = (usize, f32)> + '_ {
        let s = self.setting();
        let f = self.facts(p);
        self.regions.iter().enumerate().map(move |(i, m)| (i, m.weight(p, &f, &s))).filter(|r| r.1 > 0.0)
    }
    /// Alles, was die Bedingungen über diese Stelle wissen, mit dem Gefälle über einen Meter
    pub fn facts(&self, p: Vec2) -> Facts {
        let h = |x: f32, y: f32| self.height(p + Vec2::new(x, y), 0.5, Use::Walk);
        let g = Vec2::new(h(0.5, 0.0) - h(-0.5, 0.0), h(0.0, 0.5) - h(0.0, -0.5));
        self.setting().facts_on(p, h(0.0, 0.0), g)
    }
}
/// Der See, in dessen Umkreis die Stelle liegt. Bei mehreren der kleinste
pub(crate) fn lake_near(all: &[Lake], p: Vec2) -> Option<&Lake> {
    let has = |l: &&Lake| p.cmpge(l.lo - 12.0).all() && p.cmple(l.hi + 12.0).all();
    all.iter().filter(has).min_by(|a, b| a.area.total_cmp(&b.area))
}

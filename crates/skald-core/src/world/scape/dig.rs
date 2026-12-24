//! Graben und aufschütten: Der Boden eines Landes ändert sich, und alles, was auf ihm steht, folgt. Kacheln, Netz der
//! Wege und Gras merken es selbst am neuen [`Height`], um den Rest kümmert sich diese Datei.
use super::Scape;
use crate::{assets::Height, world::World};
use anyhow::{Context, Result, bail, ensure};
use glam::{Vec2, Vec3, Vec3Swizzles};
use serde_json::{Value, json};
use skald_land::{
    Dig, Dug, Plant,
    dig::{Area, FULL},
    flora::Kind,
};
use std::{collections::HashSet, sync::Arc};

/// Größer wird kein Loch auf einmal
const WIDEST: f32 = 40.0;
/// So viele Bäume um ein Loch stürzen, die übrigen sind einfach fort
const FALLING: usize = 8;
/// So viele Stücke stehen zusammen in einem Text des Spielstands und in einer Nachricht
pub(crate) const PART: usize = 256;

/// Steht sie noch, nachdem sich der Boden unter ihr geändert hat? Was fest verwurzelt ist, hält mehr aus
fn stands(dug: &Dug, k: &Kind, p: &Plant) -> bool {
    let (at, up) = (p.pos.xz(), dug.at(p.pos.xz()));
    if k.desc.hard() { up.abs() < 0.3 } else { up.abs() < 0.1 && dug.bare(at) < 0.5 }
}
impl World {
    /// Was im Land gegraben wurde
    pub fn dug(&self) -> Option<&Arc<Dug>> {
        self.height.as_ref()?.dug()
    }
    /// Graben, bei negativer Tiefe aufschütten. Rückgabe: Kubikmeter, die nun fehlen. Folgt diese Welt einem Server,
    /// ändert er den Boden, und hier kommt nur zurück, wie viel es wäre
    pub fn dig(&mut self, d: Dig) -> Result<f32> {
        ensure!(self.scape.is_some(), "only the ground of a land can be dug, and this scene has no land = \"…\"");
        ensure!((0.1..=WIDEST).contains(&d.radius), "a radius of {} m is not between 0.1 and {WIDEST}", d.radius);
        ensure!(d.at.is_finite() && d.depth.is_finite() && d.level.is_none_or(f32::is_finite), "a number is missing");
        let Some((h, area, volume)) = self.dig_up(d) else { return Ok(0.0) };
        if h.dug().is_some_and(|d| d.len() > FULL) {
            bail!("no more ground can be dug here: at most about a square kilometre of a land can be changed");
        }
        if self.others.follows() {
            return Ok(volume);
        }
        self.others.dug(d);
        self.topple_around(d.at, &h, area);
        self.turn_soil(h, &[area]);
        Ok(volume)
    }
    fn dig_up(&self, d: Dig) -> Option<(Height, Area, f32)> {
        let land = &self.scape.as_ref()?.country.land;
        let c = self.height.as_ref()?.dig(d, |d| land.rooms(d))?;
        Some((c.height, c.area, c.volume))
    }
    /// So, wie der Server es gesagt hat
    pub(crate) fn dig_like(&mut self, d: Dig) {
        if let Some((h, area, _)) = self.dig_up(d) {
            self.turn_soil(h, &[area]);
        }
    }
    /// Teile davon, wie [`Dug::pack`] sie liefert, zu dem, was hier schon gegraben ist
    pub(crate) fn lay_dug<'a>(&mut self, parts: impl Iterator<Item = &'a [u8]>) -> Result<()> {
        let Some(h) = self.height.clone().filter(|h| h.is_land()) else { return Ok(()) };
        let mut dug = h.dug().map_or_else(Dug::default, |d| (**d).clone());
        for p in parts {
            dug.unpack(p)?;
        }
        let new = h.with_dug(Some(Arc::new(dug)));
        let areas = h.changes(&new).unwrap_or_default();
        self.turn_soil(new, &areas);
        Ok(())
    }
    /// Beim Zurückspulen: Boden der Physik und Pflanzen haben ihren alten Stand schon
    pub(in crate::world) fn dug_again(&mut self, dug: &Option<Arc<Dug>>) {
        let same = match (self.dug(), dug) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if let Some(h) = self.height.as_ref().filter(|_| !same) {
            self.height = Some(Arc::new(h.with_dug(dug.clone())));
        }
    }
    /// Ab jetzt gilt dieser Boden. Nur in `areas` ist er anders
    fn turn_soil(&mut self, h: Height, areas: &[Area]) {
        self.height = Some(Arc::new(h));
        areas.iter().for_each(|a| self.phys.renew_soil_in(a.0, a.1));
        self.bare_roots(areas);
    }
    /// Welche Pflanzen in diesen Rechtecken keinen Boden mehr haben
    fn bare_roots(&mut self, areas: &[Area]) {
        let dug = self.dug().cloned().unwrap_or_default();
        let Some(s) = self.scape.as_mut().filter(|s| !s.country.flora.kinds.is_empty()) else { return };
        let mut torn = (*s.torn).clone();
        for (lo, hi) in areas {
            let c = &s.country;
            for p in c.flora.plants(&c.land, *lo, *hi, 0.0, &HashSet::new()) {
                if stands(&dug, &c.flora.kinds[p.kind as usize], &p) {
                    torn.remove(&p.id)
                } else {
                    torn.insert(p.id)
                };
            }
        }
        if torn == *s.torn {
            return;
        }
        s.torn = Arc::new(torn);
        s.count_gone();
        self.clear_trunks(areas, true);
    }
    /// Bäume, die gleich keinen Halt mehr haben, stürzen vom Loch weg
    fn topple_around(&mut self, at: Vec2, h: &Height, (lo, hi): Area) {
        let (Some(s), Some(dug)) = (&self.scape, h.dug()) else { return };
        let c = &s.country;
        let tree = |k: &Kind| k.desc.hard() && !k.desc.mesh;
        let mut all = c.flora.some(&c.land, lo, hi, &tree, &s.gone);
        all.retain(|p| !stands(dug, &c.flora.kinds[p.kind as usize], p));
        all.sort_by(|a, b| a.pos.xz().distance(at).total_cmp(&b.pos.xz().distance(at)).then(a.id.cmp(&b.id)));
        for p in all.into_iter().take(FALLING) {
            let way = (p.pos.xz() - at).normalize_or(Vec2::X);
            self.topple(p.id, Vec3::new(way.x, 0.0, way.y) * 2.0);
        }
    }
    /// Beim Speichern und beim Verlassen der Szene
    pub(in crate::world) fn keep_dug(&mut self) {
        let Some(s) = &self.scape else { return };
        let name = s.country.name.clone();
        let Some(d) = self.dug().cloned() else { return self.forget_dug() };
        let all: Vec<String> = d.pack(PART).iter().map(|b| crate::save::text(b)).collect();
        let kept = self.store.entry("_dug").or_insert_with(|| json!({}));
        if let Some(kept) = kept.as_object_mut() {
            kept.insert(name, json!(all));
        }
        self.store_dirty = true;
    }
    /// Im Spielstand steht nichts davon. Der Boden selbst bleibt, wie er ist
    pub(in crate::world) fn forget_dug(&mut self) {
        let Some(s) = &self.scape else { return };
        let gone = self.store.get_mut("_dug").and_then(Value::as_object_mut).map(|all| {
            all.remove(&s.country.name);
            all.is_empty()
        });
        if gone == Some(true) {
            self.store.remove("_dug");
        }
    }
    /// Vor dem Skript: so gegraben, wie der Spielstand es beschreibt
    pub(in crate::world) fn recall_dug(&mut self) -> Result<()> {
        let Some(s) = &self.scape else { return Ok(()) };
        let list = self.store.get("_dug").and_then(|f| f.get(&s.country.name)).and_then(Value::as_array).cloned();
        // Der Boden weiß es ab jetzt selbst, im laufenden Spiel wäre der Text nur Ballast
        self.forget_dug();
        let Some(list) = list else { return Ok(()) };
        let parts = list.iter().filter_map(Value::as_str).map(crate::save::bytes).collect::<Result<Vec<_>>>();
        let parts = parts.context("the dug ground of this save")?;
        self.lay_dug(parts.iter().map(|p| &p[..])).context("the dug ground of this save")
    }
}
impl Scape {
    /// Dieselben Stellen ohne Halt, wenn das Land unter ihnen neu gerechnet wurde
    pub(super) fn torn_by(country: &crate::land::Country, dug: Option<&Arc<Dug>>) -> Arc<HashSet<u64>> {
        let Some(d) = dug else { return Arc::default() };
        let mut out = HashSet::new();
        for (lo, hi) in d.areas() {
            let all = country.flora.plants(&country.land, lo, hi, 0.0, &HashSet::new());
            let bare = |p: &&Plant| !stands(d, &country.flora.kinds[p.kind as usize], p);
            out.extend(all.iter().filter(bare).map(|p| p.id));
        }
        Arc::new(out)
    }
}

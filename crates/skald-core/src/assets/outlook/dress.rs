//! Welches Material in der Fernsicht wie gemalt wird, und welche Rohnetze sie braucht.
use super::{Assets, Mats};
use crate::world::Stood;
use anyhow::Result;
use skald_asset::{
    RawMesh,
    outlook::{Layer, Look, Skin, Swatch, Thing},
};
use skald_render::{LayerDesc, MaterialDesc};
use std::{collections::HashMap, sync::Arc};

pub(super) struct Wardrobe<'a> {
    a: &'a Assets,
    mats: &'a Mats,
    looks: HashMap<String, Look>,
    swatches: HashMap<String, Option<Arc<Swatch>>>,
    ids: HashMap<String, Option<usize>>,
    pub models: Vec<RawMesh>,
    /// Zu jedem Modell: Schneidet die Textur dieses Materials seinen Umriss aus?
    pub cards: Vec<Vec<bool>>,
}
impl<'a> Wardrobe<'a> {
    pub fn new(a: &'a Assets, mats: &'a Mats) -> Self {
        let (looks, swatches, ids) = Default::default();
        Self { a, mats, looks, swatches, ids, models: vec![], cards: vec![] }
    }
    /// Materialien, die ihre Blätter in der Fernsicht behalten
    pub fn cut(&self) -> Vec<String> {
        let kept = self.looks.values().filter_map(|l| if let Look::Keep(n) = l { Some(n) } else { None });
        kept.filter(|n| self.cuts(n)).cloned().collect()
    }
    fn cuts(&self, material: &str) -> bool {
        self.mats.get(material).is_some_and(|m| m.cutout)
    }
    pub fn dress(&mut self, all: &[Stood]) -> Result<Vec<Thing>> {
        let mut out = vec![];
        for s in all {
            let Some(model) = self.model(&s.model)? else { continue };
            let names = self.models[model].materials.clone();
            let worn = |n: &String| s.paint.as_ref().and_then(|p| p.get(n)).unwrap_or(n).clone();
            let looks = names.iter().map(|n| self.look(&worn(n))).collect();
            out.push(Thing { model, at: s.at, looks, tint: s.tint, glow: s.glow });
        }
        Ok(out)
    }
    fn model(&mut self, name: &str) -> Result<Option<usize>> {
        if let Some(i) = self.ids.get(name) {
            return Ok(*i);
        }
        let i = self.a.cook.raw(name)?.map(|m| {
            self.cards.push(m.materials.iter().map(|m| self.cuts(m)).collect());
            self.models.push(m);
            self.models.len() - 1
        });
        if i.is_none() {
            log::warn!("The far view leaves out the model '{name}': its .skraw file is missing");
        }
        self.ids.insert(name.into(), i);
        Ok(i)
    }
    fn look(&mut self, name: &str) -> Look {
        if let Some(l) = self.looks.get(name) {
            return l.clone();
        }
        let l = match self.mats.get(name) {
            None => Look::Gone,
            Some(m) if m.decal.is_some() || m.veil.is_some() => Look::Gone,
            // Boden rechnet nach dem Ort in der Welt, Laub lebt von seinem Umriss
            Some(m) if m.cutout || m.ground || ["terrain", "mountain"].contains(&&*m.special) => {
                Look::Keep(name.into())
            }
            Some(m) => Look::Bake(Arc::new(self.skin(m))),
        };
        self.looks.insert(name.into(), l.clone());
        l
    }
    fn skin(&mut self, m: &MaterialDesc) -> Skin {
        let mut a = self.layer(&m.a);
        if m.bare() {
            a.swatch = None;
        }
        if m.glass.is_some() {
            // Von weitem ist eine Scheibe dunkel und glatt
            a = Layer { tint: [0.04, 0.05, 0.06], rough: 0.2, metal: 0.0, ..a };
        }
        let b = m.b.as_ref().map(|b| self.layer(b));
        Skin { a, b, emissive: m.emissive, glow_mask: m.glow_mask }
    }
    fn layer(&mut self, l: &LayerDesc) -> Layer {
        let swatch = self.swatches.entry(l.set.clone()).or_insert_with(|| {
            let small = (!l.set.is_empty()).then(|| self.a.cook.swatch(&l.set))?;
            small.inspect_err(|e| log::warn!("The far view shows no texture '{}': {e:#}", l.set)).ok()
        });
        Layer { swatch: swatch.clone(), size: l.size, uv: l.uv, tint: l.tint, rough: l.rough, metal: l.metal }
    }
}

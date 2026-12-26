use super::{Entity, World, plot::built};
use crate::{
    assets::{Assets, Height},
    scene::ZoneDesc,
};
use anyhow::Result;
use glam::Mat4;
use skald_work::through;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

const MANY: usize = 20_000;

pub(crate) struct Stood {
    pub model: String,
    pub at: Mat4,
    pub paint: Option<Arc<BTreeMap<String, String>>>,
    pub tint: [f32; 3],
    pub glow: f32,
}
fn stays(w: &World, e: &Entity, near: f32) -> bool {
    let there = e.visible && !e.unseen && e.dissolve <= 0.0 && !e.model.is_empty();
    let alone = e.char.is_none() && e.held.is_none() && e.rope.is_none() && !w.is_carried(e.id);
    there && alone && !(e.far > 0.0 && e.far <= near)
}
pub(crate) fn stood(a: &Assets, z: &ZoneDesc, land: Option<&Height>) -> Result<Vec<Stood>> {
    let mut d = a.scene(&z.scene)?;
    d.entity.retain(|e| e.character.is_none());
    d.place.retain(|p| p.base.character.is_none());
    let (w, _) = through(built(a, z, d, HashMap::new(), land))?;
    let one = |e: &Entity| {
        let light = 1.0 + (e.variation - 0.5) * 0.16;
        let tint = [0, 1, 2].map(|k| (1.0 + (e.tint[k] - 1.0) * e.tint[3]) * light);
        Stood { model: e.model.clone(), at: e.xform(), paint: e.paint.clone(), tint, glow: e.glow }
    };
    let mut all: Vec<Stood> = w.entities.iter().filter(|e| stays(&w, e, z.near)).map(one).collect();
    let fields = w.fields.iter().map(|f| (&f.looks, &f.seeds));
    for (l, seeds) in fields.filter(|(l, s)| (l.far <= 0.0 || l.far > z.near) && s.len() <= MANY) {
        all.extend(seeds.iter().filter(|s| s.scale > 0.0).map(|s| {
            let (tint, light) = (s.tint(), 1.0 + (s.variation() - 0.5) * 0.16);
            let tint = [0, 1, 2].map(|k| (1.0 + (tint[k] - 1.0) * tint[3]) * light);
            Stood { model: l.models[s.kind as usize].clone(), at: s.xform(), paint: None, tint, glow: 0.0 }
        }));
    }
    Ok(all)
}

#[cfg(test)]
mod tests;

//! Eine Bühne bauen, neben dem Editor: erst messen, dann ausleuchten.
use super::{
    Built, air,
    renew::dress,
    stage::{self, Lent, SCENE, Size},
};
use skald_core::{assets::Assets, scene::SceneDesc, script::Game};
use skald_editor::{asset::AssetKind, preview::Want};
use std::collections::BTreeSet;

pub(super) fn build(from: &Assets, w: &Want, lent: &Lent) -> Built {
    let mut size = Size::default();
    let mut a = dress(from, w, &size);
    let mut need: BTreeSet<String> = SceneDesc::load(&a, SCENE)?.models().cloned().collect();
    let thrown = air::wanted(&a, w).into_iter().flat_map(|d| d.emitter.clone()).map(|e| e.model);
    need.extend(thrown.filter(|m| !m.is_empty()));
    a.ready(&need)?;
    // Was das Spiel davon weiß, kann von einer älteren Fassung sein
    a.models.retain(|n, _| !need.contains(n));
    a.load_infos(&need)?;
    stage::lend(&mut a, lent)?;
    for _ in 0..2 {
        let world = Game::world(&a, SCENE)?;
        let new = match w.asset.kind {
            AssetKind::Effect => air::size(world.effects.get(&w.asset.name)?),
            _ => Size::of(&world, &a.models),
        };
        if new == size {
            break;
        }
        size = new;
        let models = std::mem::take(&mut a.models);
        a = dress(&a, w, &size);
        a.models = models;
        stage::lend(&mut a, lent)?;
    }
    let mut world = Game::world(&a, SCENE)?;
    air::alone(&mut world, w)?;
    Ok((a, world, size))
}

use super::World;
use crate::{
    assets::Assets,
    save::{key, key_at, tell_apart},
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_asset::apart;
use skald_work::{Steps, in_pieces, rest, within};
use std::collections::BTreeSet;

async fn fetch<T: Sync, R: Send>(all: &[T], get: impl Fn(&T) -> Result<R> + Sync) -> Result<Vec<R>> {
    if !in_pieces() {
        return apart(all, get);
    }
    let mut out = vec![];
    for x in all {
        out.push(get(x)?);
        rest().await;
    }
    Ok(out)
}

impl World {
    pub(super) async fn furnish_scene(&mut self, a: &Assets, t: &mut Steps) -> Result<Vec<(u32, String)>> {
        within("walls", self.load_walls(a)).await?;
        self.open_garage(a)?;
        rest().await;
        self.fetch_sprites()?;
        rest().await;
        t.done("walls");
        let mut born = within("things", self.furnish_things()).await?;
        t.done("things");
        within("scatter", self.furnish_ground(a, &mut born)).await?;
        t.done("scatter");
        tell_apart(&mut born, |id| self.get(id).map_or(Vec3::ZERO, |e| e.pos));
        Ok(born)
    }
    async fn furnish_things(&mut self) -> Result<Vec<(u32, String)>> {
        let mut born = vec![];
        let w = self;
        w.settle_scene();
        rest().await;
        let list = w.scene.entity.clone();
        for d in &list {
            let at = || d.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
            let id = w.spawn(d).with_context(|| format!("{}, entity '{}'", at(), d.name))?;
            born.push((id, key(d)));
            rest().await;
        }
        let ids: Vec<Option<u32>> = born.iter().map(|b| Some(b.0)).collect();
        w.hang_objects(&list, &ids)?;
        for p in w.scene.place.clone() {
            let first = w.entities.len();
            w.place(&p).with_context(|| format!("{}, [[place]]", p.origin().map_or("".into(), |o| o.to_string())))?;
            let rows = w.entities.iter().skip(first).zip(&p.rows);
            born.extend(rows.map(|(e, r)| (e.id, key_at(&e.model, r.pos))));
            rest().await;
        }
        for (i, d) in w.scene.decal.iter().enumerate() {
            w.check_decal(d).with_context(|| format!("scene {}, [[decal]] no. {}", w.scene_name, i + 1))?;
        }
        w.collect_decals();
        rest().await;
        Ok(born)
    }
    async fn furnish_ground(&mut self, a: &Assets, born: &mut Vec<(u32, String)>) -> Result<()> {
        let w = self;
        let mut soil = None;
        for s in w.scene.scatter.clone().into_iter().filter(|_| !crate::FLAT) {
            let first = w.next;
            let field = w.scatter(a, &s, &mut soil)?;
            w.grown.push((first, w.next, field));
            rest().await;
        }
        w.lay_maps(|id, d| born.push((id, key(d)))).await
    }
    pub(super) async fn load_walls(&mut self, a: &Assets) -> Result<()> {
        if crate::FLAT {
            return Ok(());
        }
        let solid: BTreeSet<String> = self.scene.walls().filter(|m| !self.phys.has_mesh(m)).cloned().collect();
        let solid: Vec<_> = solid.into_iter().collect();
        let mut hull: BTreeSet<String> = self.scene.solids("hull").cloned().collect();
        hull.extend(self.scene.physics.hulls.iter().cloned());
        let hull: Vec<_> = hull.into_iter().collect();
        let made = fetch(&solid, |m| a.solid(m)).await?;
        for (m, t) in solid.into_iter().zip(made) {
            self.phys.meshes.entry(m).or_default().tri = Some(t);
        }
        let faces = fetch(&hull, |m| a.surface(m)).await?;
        for (m, t) in hull.iter().zip(faces) {
            self.phys.add_hull(m, &t)?;
            rest().await;
        }
        Ok(())
    }
}

use super::{Entity, Link, Tree, World, kind::Kind, tree::Stage};
use crate::{
    assets::{Assets, Height, Needs},
    phys::Solid,
    scene::{SceneDesc, ZoneDesc},
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_render::Field;
use skald_work::{Aside, Steps, aside_in_pieces, rest};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, OnceLock},
};

pub(super) struct Plot {
    things: VecDeque<(Entity, Option<Solid>)>,
    tree: Tree,
    born: Vec<(u32, String)>,
    ids: HashMap<u32, u32>,
    meshes: HashMap<String, crate::phys::Faces>,
    pub scene: SceneDesc,
    pub height: Option<Height>,
    by: Vec3,
    pub fields: Vec<Arc<Field>>,
}
pub(super) struct Job {
    pub need: Arc<OnceLock<Needs>>,
    pub land: Option<Arc<Height>>,
    work: Aside<Result<Plot>>,
}
impl Job {
    pub fn begin(w: &World, a: Assets, z: &ZoneDesc) -> Self {
        let need = Arc::new(OnceLock::new());
        let (z, told) = (z.clone(), need.clone());
        let (chars, land, on) = (w.chars.clone(), w.height.clone(), w.height.clone());
        let work = async move {
            let _ = told.set(a.find_needs_of(&z.scene).await?);
            Plot::new(&a, &z, chars, land.as_deref()).await
        };
        Self { need, land: on, work: aside_in_pieces("zone", work) }
    }
    pub fn settled(&self) -> impl Future<Output = ()> + Send + use<> {
        self.work.settled()
    }
    pub fn finish(self, z: &ZoneDesc) -> Result<Plot> {
        let r = self.work.join().unwrap_or_else(|_| anyhow::bail!("building it crashed"));
        r.with_context(|| format!("zone '{}'", z.scene))
    }
}
impl Plot {
    async fn new(a: &Assets, z: &ZoneDesc, chars: HashMap<String, Kind>, land: Option<&Height>) -> Result<Self> {
        let desc = a.scene(&z.scene)?;
        rest().await;
        let own = desc.height.is_some();
        let (mut w, born) = built(a, z, desc, chars, land).await?;
        rest().await;
        let height = w.height.take().filter(|_| own).map(|h| h.moved(z.pos));
        let all = w.entities.take().map(|x| x.0);
        let things = all.map(|e| (w.phys.solid_of(e.id), e)).map(|(s, e)| (e, s)).collect();
        let tree = std::mem::take(&mut w.tree);
        let mut scene = std::mem::take(&mut w.scene);
        scene.moved(z.pos);
        let fields = w.fields.iter().map(|f| Arc::new(f.moved(z.pos))).collect();
        let meshes = std::mem::take(&mut w.phys.meshes);
        Ok(Self { fields, things, tree, born, ids: HashMap::new(), meshes, scene, height, by: z.pos })
    }
    pub fn settle(&mut self, w: &mut World, n: usize) -> Result<bool> {
        for (k, m) in self.meshes.drain() {
            w.phys.meshes.entry(k).or_default().fill(m);
        }
        for _ in 0..n {
            let Some((e, solid)) = self.things.pop_front() else { break };
            self.stand(w, e, solid)?;
        }
        Ok(self.things.is_empty())
    }
    fn stand(&mut self, w: &mut World, mut e: Entity, solid: Option<Solid>) -> Result<()> {
        let (id, old) = (w.new_id(), e.id);
        self.ids.insert(old, id);
        (e.id, e.bond) = (id, Default::default());
        e.pos += self.by;
        e.prev = e.xform();
        if let Some(c) = &mut e.char {
            c.shift(self.by);
        }
        e.light.iter_mut().filter_map(|l| l.target.as_mut()).for_each(|t| *t += self.by);
        e.rope.iter_mut().for_each(|r| r.shift(self.by));
        if let Some(b) = &e.boat {
            w.phys.launch(id, b, e.pos, e.rot, e.scale.x)?;
        }
        if let Some(b) = &mut e.body {
            b.at.0 += self.by;
            b.rode.0 += self.by;
            match solid {
                Some(s) => w.phys.put_solid(id, s, &b.desc, self.by),
                None if b.on && b.mass > 0.0 => w.phys.dynamic(id, &b.desc, &e.model, e.pos, e.rot, e.scale, b.mass)?,
                None => {}
            }
        }
        w.entities.push(e);
        self.hang(w, old, id)?;
        w.start_effect(id)
    }
    fn hang(&self, w: &mut World, old: u32, id: u32) -> Result<()> {
        if !self.tree.has(old) {
            return Ok(());
        }
        let mut hang = |id: u32, up: u32, link: Link| -> Result<()> {
            let own = w.entities.place(id);
            w.hang_below(id, Some(up), link.local, link.socket)?;
            w.entities.put(id, own);
            Ok(())
        };
        let own = self.tree.link(old);
        if let Some(up) = own.parent.and_then(|up| self.ids.get(&up)) {
            hang(id, *up, own)?;
        }
        for child in self.tree.children(old) {
            if let Some(there) = self.ids.get(child) {
                hang(*there, id, self.tree.link(*child))?;
            }
        }
        if !own.active {
            w.activate(id, false)?;
        }
        Ok(())
    }
    pub fn born(&mut self) -> Vec<(u32, String)> {
        let ids = &self.ids;
        std::mem::take(&mut self.born).into_iter().filter_map(|(id, k)| Some((*ids.get(&id)?, k))).collect()
    }
    pub fn ids(self) -> Vec<(u32, u32)> {
        let mut all: Vec<_> = self.ids.into_iter().map(|(old, new)| (new, old)).collect();
        all.sort_unstable_by_key(|i| i.1);
        all
    }
}
pub(super) async fn built(
    a: &Assets,
    z: &ZoneDesc,
    desc: SceneDesc,
    chars: HashMap<String, Kind>,
    land: Option<&Height>,
) -> Result<(Box<World>, Vec<(u32, String)>)> {
    let own = desc.height.is_some();
    let mut w = World::lay_out(a, &z.scene, desc, 7).await?;
    if !own {
        w.height = land.map(|h| Arc::new(h.moved(-z.pos)));
    }
    w.chars = chars;
    let born = w.furnish_scene(a, &mut Steps::new()).await?;
    Ok((w, born))
}
trait Move {
    fn moved(&mut self, by: Vec3);
}
impl Move for SceneDesc {
    fn moved(&mut self, by: Vec3) {
        for l in &mut self.light {
            l.pos += by;
            l.target = l.target.map(|t| t + by);
        }
        self.fire.iter_mut().for_each(|f| f.pos += by);
        self.mist.iter_mut().for_each(|m| m.pos += by);
        self.indoor.iter_mut().for_each(|r| r.pos += by);
        self.shift_yard(by);
        self.sound.shift(by);
        self.mood.iter_mut().for_each(|m| m.pos += by);
        self.decal.iter_mut().for_each(|d| d.pos += by);
        self.water.iter_mut().for_each(|w| w.shift(by));
    }
}
impl World {
    pub(crate) fn remove_all(&mut self, ids: &[u32]) {
        let (all, gone) = self.with_hung(ids);
        self.tape_last(&all);
        for id in &all {
            self.scrap(*id);
            self.clear_wreck(*id);
            self.phys.remove(*id);
            if let Some(p) = &mut self.flat {
                p.space.remove(*id);
            }
        }
        self.phys.drop_pegs(|e| gone.contains(&e.id));
        self.panes.forget(|id| gone.contains(&id));
        self.yard.carts.retain(|c| !gone.contains(&c.id));
        self.yard.volumes.retain(|v| !gone.contains(&v.id) && v.on.is_none_or(|on| !gone.contains(&on.0)));
        self.fires.list.retain(|id, _| !gone.contains(id));
        self.fx.sources.retain(|e| e.follow.is_none_or(|f| !gone.contains(&f)) && !gone.contains(&e.id));
        if let [id] = all[..] {
            if let Some(i) = self.index(id) {
                self.entities.remove(i);
            }
        } else {
            self.entities.retain(|e| !gone.contains(&e.id));
        }
        for id in all {
            if self.tree.has(id) {
                self.tree.remove(id);
            }
        }
    }
    fn with_hung(&self, ids: &[u32]) -> (Vec<u32>, HashSet<u32>) {
        let (mut all, mut gone) = (vec![], HashSet::new());
        let wheels = |id: u32| self.yard.carts.iter().filter(move |c| c.id == id).flat_map(|c| &c.wheels).copied();
        let mut open: Vec<u32> = ids.iter().rev().copied().collect();
        while let Some(id) = open.pop() {
            if gone.insert(id) {
                all.push(id);
                open.extend(wheels(id));
                open.extend(self.tree.children(id).iter().rev());
            }
        }
        (all, gone)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scene::{ColliderDesc, EntityDesc, object::Place},
        world::AttachTo,
    };
    #[test]
    fn what_hangs_goes_with_its_body() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let solid = ColliderDesc { shape: "box".into(), size: vec![1.0, 1.0, 1.0], ..Default::default() };
        let d = EntityDesc { collider: Some(solid), ..Default::default() };
        let before = w.phys.count();
        let ids: Vec<u32> = (0..3).map(|_| w.spawn(&d).unwrap()).collect();
        for k in [1, 2] {
            w.hang_below(ids[k], Some(ids[k - 1]), Place::default(), AttachTo::Root).unwrap();
        }
        w.remove(ids[0]);
        assert!(w.entities.is_empty());
        assert_eq!(w.phys.count(), before, "invisible walls stay behind");
    }
    #[test]
    fn a_zone_keeps_its_tree_even_if_the_child_comes_first() {
        let new = || World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let (mut w, mut from) = (new(), new());
        w.add("", "");
        let ids: Vec<u32> = (0..3).map(|_| from.add("", "")).collect();
        from.hang_below(ids[0], Some(ids[2]), Place::at(Vec3::Y), AttachTo::Root).unwrap();
        from.hang_below(ids[1], Some(ids[0]), Place::at(Vec3::Y), AttachTo::Root).unwrap();
        from.tree.switch(ids[1], false);
        from.settle();
        let mut p = Plot {
            things: from.entities.take().map(|x| (x.0, None)).collect(),
            tree: std::mem::take(&mut from.tree),
            born: vec![],
            ids: HashMap::new(),
            meshes: HashMap::new(),
            scene: SceneDesc::default(),
            height: None,
            by: Vec3::X * 10.0,
            fields: vec![],
        };
        assert!(p.settle(&mut w, 9).unwrap());
        w.settle();
        let now: Vec<u32> = ids.iter().map(|id| p.ids[id]).collect();
        let ups: Vec<Option<u32>> = now.iter().map(|id| w.tree.parent(*id)).collect();
        assert_eq!(ups, [Some(now[2]), Some(now[0]), None]);
        assert_eq!(w.get(now[1]).unwrap().pos, Vec3::new(10.0, 2.0, 0.0));
        assert!(w.get(now[1]).unwrap().is_off() && !w.get(now[0]).unwrap().is_off());
    }
}

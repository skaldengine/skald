//! Eine Zone, wie sie neben dem Spiel entsteht, und wie sie Stück für Stück in die Welt kommt.
use super::{Entity, World, kind::Kind, things::HANGS};
use crate::{
    assets::{Assets, Height, Needs},
    phys::Solid,
    scene::{SceneDesc, ZoneDesc},
};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_render::Field;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, OnceLock},
    thread::JoinHandle,
};

/// Fertige Zone, noch nicht in der Welt
pub(super) struct Plot {
    things: VecDeque<(Entity, Option<Solid>)>,
    /// Nummern und Schlüssel der Dinge aus der Szenendatei
    born: Vec<(u32, String)>,
    /// Alte und neue Nummern
    ids: HashMap<u32, u32>,
    meshes: HashMap<String, crate::phys::Faces>,
    pub scene: SceneDesc,
    /// Eigene Höhenkarte, schon am richtigen Ort
    pub height: Option<Height>,
    by: Vec3,
    /// Schon am richtigen Ort
    pub fields: Vec<Arc<Field>>,
}
/// Eine Zone im Bau
pub(super) struct Job {
    /// Steht fest, lange bevor die Zone fertig ist
    pub need: Arc<OnceLock<Needs>>,
    work: JoinHandle<Result<Plot>>,
}
impl Job {
    pub fn begin(w: &World, a: &Assets, z: &ZoneDesc) -> Result<Self> {
        let need = Arc::new(OnceLock::new());
        let (a, z, told) = (a.clone(), z.clone(), need.clone());
        let (chars, land) = (w.chars.clone(), w.height.clone());
        let work = move || {
            let _ = told.set(a.needs_of(&z.scene)?);
            Plot::new(&a, &z, chars, land.as_deref())
        };
        let work = std::thread::Builder::new().name("zone".into()).stack_size(8 << 20).spawn(work)?;
        Ok(Self { need, work })
    }
    pub fn finish(self, z: &ZoneDesc) -> Result<Plot> {
        let r = self.work.join().unwrap_or_else(|_| anyhow::bail!("building it crashed"));
        r.with_context(|| format!("zone '{}'", z.scene))
    }
}
impl Plot {
    fn new(a: &Assets, z: &ZoneDesc, chars: HashMap<String, Kind>, land: Option<&Height>) -> Result<Self> {
        let desc = a.scene(&z.scene)?;
        let own = desc.height.is_some();
        let (mut w, born) = built(a, z, desc, chars, land)?;
        let height = w.height.take().filter(|_| own).map(|h| h.moved(z.pos));
        let all = w.entities.take().map(|x| x.0);
        let things = all.map(|e| (w.phys.solid_of(e.id), e)).map(|(s, e)| (e, s)).collect();
        let mut scene = std::mem::take(&mut w.scene);
        scene.moved(z.pos);
        let fields = w.fields.iter().map(|f| Arc::new(f.moved(z.pos))).collect();
        let meshes = std::mem::take(&mut w.phys.meshes);
        Ok(Self { fields, things, born, ids: HashMap::new(), meshes, scene, height, by: z.pos })
    }
    /// Die nächsten `n` Dinge hinstellen. `true`, wenn alle stehen.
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
        let id = w.new_id();
        self.ids.insert(e.id, id);
        e.id = id;
        e.pos += self.by;
        e.prev = e.xform();
        if let Some(c) = &mut e.char {
            c.shift(self.by);
        }
        // Orte in der Welt, an denen nichts hängt
        e.light.iter_mut().filter_map(|l| l.target.as_mut()).for_each(|t| *t += self.by);
        e.rope.iter_mut().for_each(|r| r.shift(self.by));
        if let Some(a) = &mut e.attach {
            a.parent = self.ids.get(&a.parent).copied().unwrap_or(0);
        }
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
        w.start_effect(id)
    }
    /// Dinge aus der Szenendatei mit ihrer neuen Nummer
    pub fn born(&mut self) -> Vec<(u32, String)> {
        let ids = &self.ids;
        std::mem::take(&mut self.born).into_iter().filter_map(|(id, k)| Some((*ids.get(&id)?, k))).collect()
    }
    /// Neue und alte Nummern, nach den alten geordnet
    pub fn ids(self) -> Vec<(u32, u32)> {
        let mut all: Vec<_> = self.ids.into_iter().map(|(old, new)| (new, old)).collect();
        all.sort_unstable_by_key(|i| i.1);
        all
    }
}
/// Die Welt einer Zone, um ihren eigenen Nullpunkt. `land`: Boden der Szene, in der sie liegt
pub(super) fn built(
    a: &Assets,
    z: &ZoneDesc,
    desc: SceneDesc,
    chars: HashMap<String, Kind>,
    land: Option<&Height>,
) -> Result<(World, Vec<(u32, String)>)> {
    let own = desc.height.is_some();
    let mut w = World::empty(a, &z.scene, desc, 7)?;
    if !own {
        w.height = land.map(|h| Arc::new(h.moved(-z.pos)));
    }
    w.chars = chars;
    let born = w.furnish_scene(a)?;
    Ok((w, born))
}
trait Move {
    fn moved(&mut self, by: Vec3);
}
impl Move for SceneDesc {
    /// Lichter, Wasser und Schwaden an einen anderen Ort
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
    /// Viele Dinge auf einmal entfernen, samt dem, was an ihnen hängt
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
        self.panes.unseen.retain(|u| !gone.contains(&u.0));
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
    }
    /// Diese Dinge, die Räder ihrer Wagen und alles, was an ihnen hängt: Auch das hat Körper und Effekte
    fn with_hung(&self, ids: &[u32]) -> (Vec<u32>, HashSet<u32>) {
        let mut all = ids.to_vec();
        let mut gone: HashSet<u32> = ids.iter().copied().collect();
        for c in self.yard.carts.iter().filter(|c| ids.contains(&c.id)) {
            all.extend(c.wheels.iter().filter(|w| gone.insert(**w)));
        }
        loop {
            let n = all.len();
            for e in self.entities.of(HANGS) {
                if e.attach.as_ref().is_some_and(|a| gone.contains(&a.parent)) && gone.insert(e.id) {
                    all.push(e.id);
                }
            }
            if all.len() == n {
                return (all, gone);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scene::{ColliderDesc, EntityDesc},
        world::{Attach, AttachTo},
    };
    use glam::Mat4;
    #[test]
    fn what_hangs_goes_with_its_body() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let solid = ColliderDesc { shape: "box".into(), size: vec![1.0, 1.0, 1.0], ..Default::default() };
        let d = EntityDesc { collider: Some(solid), ..Default::default() };
        let before = w.phys.count();
        let ids: Vec<u32> = (0..3).map(|_| w.spawn(&d).unwrap()).collect();
        // Eins hängt am anderen
        for k in [1, 2] {
            let hung = Attach { parent: ids[k - 1], to: AttachTo::Root, local: Mat4::IDENTITY };
            w.get_mut(ids[k]).unwrap().attach = Some(hung);
        }
        w.remove(ids[0]);
        assert!(w.entities.is_empty());
        assert_eq!(w.phys.count(), before, "invisible walls stay behind");
    }
}

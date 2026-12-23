//! Eine Zone, wie sie neben dem Spiel entsteht, und wie sie Stück für Stück in die Welt kommt.
use super::{Entity, World, kind::Kind};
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
        let mut w = World::empty(a, &z.scene, desc, 7)?;
        if !own {
            w.height = land.map(|h| Arc::new(h.moved(-z.pos)));
        }
        w.chars = chars;
        let born = w.furnish_scene(a)?;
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
            w.phys.meshes.entry(k).or_insert(m);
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
                Some(s) => w.phys.put_solid(id, s, self.by),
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
    pub(super) fn remove_all(&mut self, ids: &[u32]) {
        let gone: HashSet<u32> = ids.iter().copied().collect();
        for id in ids {
            self.clear_wreck(*id);
            self.phys.remove(*id);
        }
        self.yard.volumes.retain(|v| !gone.contains(&v.id));
        self.fx.sources.retain(|e| e.follow.is_none_or(|f| !gone.contains(&f)) && !gone.contains(&e.id));
        self.entities.retain(|e| !gone.contains(&e.id) && e.attach.as_ref().is_none_or(|a| !gone.contains(&a.parent)));
    }
}

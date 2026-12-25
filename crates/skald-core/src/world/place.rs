//! Viele gleiche Dinge aus `[[place]]` hinstellen, und Prefabs, die ein Skript haben will.
use super::{AttachTo, Body, Entity, World};
use crate::scene::{EntityDesc, LightDesc, PlaceDesc, PrefabDesc, SceneDesc, quat_deg};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use skald_render::WaterSet;
use std::sync::Arc;

type Told = serde_json::Map<String, serde_json::Value>;
fn shared(all: &Told) -> Option<Arc<Told>> {
    (!all.is_empty()).then(|| Arc::new(all.clone()))
}
impl World {
    pub(super) fn give_parts(&mut self, i: usize, d: &EntityDesc) {
        let e = &mut self.entities[i];
        (e.parts, e.components) = (shared(&d.parts), shared(&d.components));
        if e.parts.is_some() || e.components.is_some() {
            self.unwired.push(e.id);
        }
    }
    /// Prefabs auf dem Boden absetzen
    pub(super) fn settle_scene(&mut self) {
        let mut s = std::mem::take(&mut self.scene);
        let wet = self.lift(&mut s);
        self.scene = s;
        if wet {
            let all: Vec<_> = self.places().flat_map(|s| s.water.clone()).collect();
            self.water = Arc::new(WaterSet::new(&all));
        }
    }
    /// Was auf dem Boden steht, auf den dieser Welt heben. `true`: auch Wasser wurde bewegt
    pub fn lift(&self, s: &mut SceneDesc) -> bool {
        let h = self.height.as_ref();
        s.settle(|x, z| h.map_or(0.0, |h| h.at(x, z)))
    }
    /// Eins je Zeile. Farben und Festkörper teilen sie sich.
    pub(crate) fn place(&mut self, p: &PlaceDesc) -> Result<()> {
        for m in p.models.iter().filter(|m| !m.is_empty()) {
            ensure!(self.models.contains_key(m), "Model '{m}' is not loaded. Is there a file models/{m}.skraw?");
            let (model, paint, shade) = (m.clone(), p.base.paint.clone(), p.base.shade.clone());
            self.check_paint(&EntityDesc { model, paint, shade, ..Default::default() })?;
        }
        let paint = (!p.base.paint.is_empty()).then(|| Arc::new(p.base.paint.clone()));
        let shade = (!p.base.shade.is_empty()).then(|| Arc::new(p.base.shade.clone()));
        let (parts, components) = (shared(&p.base.parts), shared(&p.base.components));
        let solid = p.base.collider.as_ref().map(|c| Arc::new(c.clone()));
        let boat = p.base.boat.clone().map(Arc::new);
        self.entities.reserve(p.rows.len());
        for (nr, r) in p.rows.iter().enumerate() {
            let id = self.add("", &p.models[r.model as usize]);
            let mut y = r.pos.y;
            if p.base.ground {
                y += self.ground(r.pos.x, r.pos.z);
            }
            let e = self.entities.last_mut().unwrap();
            e.describe(&p.base);
            (e.pos, e.rot, e.scale) = (Vec3::new(r.pos.x, y, r.pos.z), quat_deg(r.rot), r.scale);
            (e.variation, e.snow, e.glow) = (r.variation, r.snow, r.glow);
            (e.paint, e.row, e.parts) = (paint.clone(), Some(nr as u32), parts.clone());
            e.shade.clone_from(&shade);
            e.components.clone_from(&components);
            e.prev = e.xform();
            if parts.is_some() || components.is_some() {
                self.unwired.push(id);
            }
            let e = self.entities.last_mut().unwrap();
            if let Some(b) = &boat {
                e.boat = Some(b.clone());
                self.phys.launch(id, b, e.pos, e.rot, e.scale.x).with_context(|| format!("line {}", r.line))?;
            }
            if let Some(desc) = &solid {
                let desc = desc.clone();
                e.body =
                    Some(Body { desc, mass: p.base.mass, on: false, at: Default::default(), rode: Default::default() });
                self.collider(id, true).with_context(|| format!("line {}", r.line))?;
            }
            self.dress2(id, &p.base).with_context(|| format!("line {}", r.line))?;
            if p.base.effect.is_some() {
                self.start_effect(id).with_context(|| format!("line {}", r.line))?;
            }
            // Aus einem Prefab, das ein Skript hinstellt: Spielstand und Mitspieler erfahren davon wie von jedem Ding
            if p.base.save || self.others.births.is_some() {
                let d = p.single(r);
                self.remember_spawned(id, &d);
                self.others.births.iter_mut().for_each(|b| b.push((id, Box::new(d.clone()))));
            }
        }
        Ok(())
    }
    /// Ein Prefab aus einem Skript. Zurück kommt ein leeres Ding, an dem alles Feste hängt: Es zieht seine Teile mit
    /// und nimmt sie mit sich fort. Figuren und lose Körper sind frei.
    pub fn spawn_prefab(&mut self, d: &PrefabDesc) -> Result<u32> {
        let p = self.scene.prefabs.get(&d.prefab).cloned().with_context(|| {
            let have: Vec<_> = self.scene.prefabs.keys().collect();
            format!("Prefab '{}' is not loaded. Add it to preload in the scene file. Loaded: {have:?}", d.prefab)
        })?;
        ensure!(
            p.scatter.is_empty() && p.water.is_empty() && p.mist.is_empty() && p.indoor.is_empty(),
            "Prefab '{}' has scatter, water, mist or indoor. Scripts can only place prefabs without them",
            d.prefab
        );
        let mut s = SceneDesc::default();
        s.put(&p, d, None);
        let h = self.height.clone();
        let ground = |x: f32, z: f32| h.as_ref().map_or(0.0, |h| h.at(x, z));
        s.settle(ground);
        let root = self.add(&d.name, "");
        let y = if d.ground { ground(d.pos.x, d.pos.z) } else { 0.0 };
        let e = self.entities.last_mut().unwrap();
        (e.pos, e.rot, e.scale) = (d.pos + Vec3::Y * y, quat_deg(d.rot), Vec3::splat(d.scale));
        e.prev = e.xform();
        let first = self.next;
        let things = self.furnish_prefab(&s).inspect_err(|_| self.take_back(root))?;
        let free = |e: &Entity| {
            let loose = e.is_free2() || e.body.as_ref().is_some_and(|b| b.mass > 0.0);
            e.is_child() || e.char.is_some() || e.parts.is_some() || e.components.is_some() || loose
        };
        for i in self.entities.partition_point(|e| e.id < first)..self.entities.len() {
            if !free(&self.entities[i]) {
                self.hang_as_one(self.entities[i].id, root)?;
            }
        }
        self.furnish_prefab_yard(&s, &things, root).inspect_err(|_| self.take_back(root))?;
        Ok(root)
    }
    pub(super) fn hang_as_one(&mut self, id: u32, root: u32) -> Result<()> {
        let local = self.place_now(id).seen_from(self.place_now(root));
        self.hang_below(id, Some(root), local, AttachTo::Fixed)
    }
    /// Alles wieder fort, was seit diesem Ding entstand
    fn take_back(&mut self, root: u32) {
        let made: Vec<u32> = (root..self.next).collect();
        self.remove_all(&made);
    }
    /// Gibt die Nummern der einzelnen Dinge zurück, in der Reihenfolge der Datei
    fn furnish_prefab(&mut self, s: &SceneDesc) -> Result<Vec<u32>> {
        let one = |e: &EntityDesc| self.spawn(e).with_context(|| format!("entity '{}'", e.name));
        let things: Vec<u32> = s.entity.iter().map(one).collect::<Result<_>>()?;
        for p in &s.place {
            self.place(p)?;
        }
        for l in &s.light {
            let light = Some(LightDesc { pos: Vec3::ZERO, ..l.clone() });
            self.spawn(&EntityDesc { pos: l.pos, light, ..Default::default() })?;
        }
        Ok(things)
    }
    /// Datei und Zeile, aus der ein Ding stammt: `scenes/valley/rocks.toml:120`
    pub fn whence(&self, e: &Entity) -> Option<String> {
        let o = e.origin.as_ref()?;
        let row = e.row.and_then(|r| {
            let p = self.scene.place.iter().find(|p| p.origin().is_some_and(|x| Arc::ptr_eq(x, o)))?;
            p.rows.get(r as usize)
        });
        Some(row.map_or_else(|| o.to_string(), |r| format!("{}:{}", o.file, r.line)))
    }
}

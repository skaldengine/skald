//! Eine Welt aus ihrer Szene aufbauen: Figuren laden, Boden und Wände anlegen, Dinge hinstellen, Bewuchs verteilen.
use super::{Body, World};
use crate::{
    assets::{Assets, Height},
    fx::Fx,
    input::Input,
    phys::Phys,
    scene::{CamDesc, ColliderDesc, Placed, Rng, ScatterDesc, SceneDesc, Surface},
    ui::Ui,
};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use rayon::prelude::*;
use skald_render::{Camera, Field, Looks, Seed, WaterSet};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

impl World {
    pub fn new(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        let mut w = Self::empty(a, name, scene, seed)?;
        for n in a.characters()? {
            w.load_char(a, &n)?;
        }
        w.furnish_scene(a)?;
        w.plan_zones();
        w.tend_zones(a, true)?;
        w.tiles();
        w.phys.step(1.0 / 60.0, |_, _, _| {});
        Ok(w)
    }
    /// Alles aufstellen, was in der Szene steht
    pub(super) fn furnish_scene(&mut self, a: &Assets) -> Result<()> {
        let name = self.scene_name.clone();
        let w = self;
        w.load_walls(a)?;
        for d in w.scene.entity.clone() {
            w.spawn(&d).with_context(|| format!("scenes/{name}.toml, entity '{}'", d.name))?;
        }
        for s in w.scene.scatter.clone() {
            w.scatter(a, &s)?;
        }
        Ok(())
    }
    /// Die Welt vor dem ersten Ding
    pub(super) fn empty(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        let height = match scene.height.as_deref() {
            Some("") => None,
            Some(n) => Some(a.height_map(n).with_context(|| format!("scenes/{name}.toml, height"))?),
            None => a.height.clone(),
        };
        Ok(Self {
            entities: vec![],
            fields: vec![],
            scene_name: name.into(),
            time: 0.0,
            dt: 1.0 / 60.0,
            cam: camera(&scene.camera),
            cut: true,
            shake: 0.0,
            fade: 1.0,
            rng: Rng(seed),
            height,
            phys: Phys::default(),
            fx: Fx::default(),
            ui: Ui::new(a.font.clone()),
            audio: vec![],
            stamps: vec![],
            water: Arc::new(WaterSet::new(&scene.water)),
            zones: vec![],
            flood: None,
            eye: scene.camera.pos,
            seen_from: None,
            drops: vec![],
            events: vec![],
            input: Input::default(),
            last_down: 0,
            time_scale: 1.0,
            hitstop: 0.0,
            goto: None,
            prepare: None,
            arrival: None,
            moved: None,
            lead: 0.0,
            quit: false,
            store: Default::default(),
            store_dirty: false,
            log: vec![],
            models: a.models.clone(),
            materials: a.materials()?.into_iter().map(|m| m.0).collect(),
            chars: HashMap::new(),
            next: 1,
            scene,
        })
    }
    /// Dreiecke für Wände, an denen Sehstrahlen und Figuren hängen bleiben, gleichzeitig laden
    fn load_walls(&mut self, a: &Assets) -> Result<()> {
        let solid: BTreeSet<String> = self
            .scene
            .entity
            .iter()
            .filter(|e| e.collider.as_ref().is_some_and(|c| c.shape == "mesh"))
            .map(|e| e.model.clone())
            .collect();
        solid.par_iter().try_for_each(|m| a.surface(m).map(|_| ()))?;
        for m in &solid {
            self.phys.add_mesh(m, &a.surface(m)?)?;
        }
        Ok(())
    }
    fn scatter(&mut self, a: &Assets, s: &ScatterDesc) -> Result<()> {
        let body = (s.collide > 0.0).then(|| {
            Arc::new(ColliderDesc { shape: "capsule".into(), size: vec![s.collide, 1.2], offset: Vec3::ZERO })
        });
        let soil = if s.on.is_empty() { None } else { Some(self.soil(a, s)?) };
        let height: Option<Arc<Height>> = self.height.clone();
        let all = s.place(height.as_deref(), soil.as_ref());
        // Was nichts aufhält, muss kein Ding sein: Als Feld kostet es das Spiel nichts
        let Some(body) = body else {
            self.sow(s, &all);
            return Ok(());
        };
        for p in all {
            self.plant(s, &p, &body)?;
        }
        Ok(())
    }
    fn sow(&mut self, s: &ScatterDesc, all: &[Placed]) {
        if all.is_empty() {
            return;
        }
        let looks = Looks { models: s.models.clone(), snow: s.snow, far: s.far, wind: s.wind, rt: s.rt };
        let size = |m: &String| self.models.get(m).map_or(1.0, |i| i.radius + i.center.length());
        let sizes: Vec<f32> = s.models.iter().map(size).collect();
        let seeds = all.par_iter().map(|p| Seed::new(p.pos, p.rot, p.scale, p.model, p.variation)).collect();
        self.fields.push(Arc::new(Field::new(looks, seeds, &sizes)));
    }
    /// Oberfläche der Dinge, auf denen dieser Bewuchs steht
    fn soil(&self, a: &Assets, s: &ScatterDesc) -> Result<Surface> {
        let mut f = Surface::default();
        for e in &self.entities {
            if !e.model.is_empty()
                && e.char.is_none()
                && s.on.iter().any(|n| *n == e.name || *n == e.model || e.tags.contains(n))
            {
                f.add(&a.surface(&e.model)?, e.xform(), s.max_slope);
            }
        }
        for x in &self.fields {
            for s2 in x.seeds.iter().filter(|q| s.on.contains(&x.looks.models[q.kind as usize])) {
                f.add(&a.surface(&x.looks.models[s2.kind as usize])?, s2.xform(), s.max_slope);
            }
        }
        Ok(f)
    }
    fn plant(&mut self, s: &ScatterDesc, p: &Placed, d: &Arc<ColliderDesc>) -> Result<()> {
        let id = self.add("", &s.models[p.model]);
        let e = self.entities.last_mut().unwrap();
        (e.pos, e.rot, e.scale) = (p.pos, p.rot, Vec3::splat(p.scale));
        e.snow = s.snow * (0.55 + 0.6 * p.variation);
        e.far = s.far * (0.4 + 0.6 * p.variation);
        (e.wind, e.variation, e.rt) = (s.wind, p.variation, s.rt);
        e.prev = e.xform();
        // Steht senkrecht, auch wenn das Ding geneigt ist
        e.body =
            Some(Body { desc: d.clone(), mass: 0.0, on: true, at: (e.pos, e.rot, e.scale), rode: (e.pos, e.rot) });
        self.phys.fixed(id, d, "", p.pos, Quat::IDENTITY, Vec3::splat(p.scale))
    }
}
/// Kamera beim Start der Szene
fn camera(c: &CamDesc) -> Camera {
    Camera {
        pos: c.pos,
        target: c.target,
        fov: c.fov,
        roll: 0.0,
        focus: if c.focus > 0.0 { c.focus } else { c.pos.distance(c.target) },
        aperture: c.aperture,
        see_through: 0.0,
    }
}

//! Eine Welt aus ihrer Szene aufbauen: Figuren laden, Boden und Wände anlegen, Dinge hinstellen, Bewuchs verteilen.
use super::{Cloths, Moods, World, Wrecks, Yard};
use crate::{
    acoustics::Acoustics,
    assets::Assets,
    audio::book::Book,
    fx::Fx,
    input::Input,
    phys::{Phys, Rules},
    save::{Memory, key, key_at},
    scene::{CamDesc, Rng, SceneDesc},
    story::Story,
    ui::Ui,
    weather::Weather,
};
use anyhow::{Context, Result};
use rayon::prelude::*;
use skald_asset::MeshInfo;
use skald_render::{Camera, MaterialDesc, WaterSet};
use skald_work::part;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

/// Alle Modelle. Wer nur aus einem Material mit special = "terrain" besteht, ist Gelände
pub(super) fn grounds(a: &Assets, mats: &[(String, MaterialDesc)]) -> HashMap<String, Arc<MeshInfo>> {
    let mut all = a.models.clone();
    for m in all.values_mut() {
        let [only] = &m.materials[..] else { continue };
        if mats.iter().any(|(n, d)| n == only && d.special == "terrain") {
            Arc::make_mut(m).ground = true;
        }
    }
    all
}

impl World {
    pub fn new(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        let mut w = {
            part!("files");
            let mut w = Self::empty(a, name, scene, seed)?;
            w.story = Arc::new(Story::load(a)?);
            w
        };
        {
            part!("characters");
            for n in a.characters()? {
                w.load_char(a, &n)?;
            }
        }
        let born = w.furnish_scene(a)?;
        w.furnish_yard(None)?;
        w.set_the_mood(a)?;
        w.watch(name, born);
        w.plan_zones();
        {
            part!("zones");
            w.tend_zones(a, true)?;
        }
        w.tend_decals();
        {
            part!("physics");
            w.tiles();
            w.phys.step(1.0 / 60.0, |_, _, _| {});
        }
        w.begin_water();
        part!("ways");
        w.plan_nav(a)?;
        Ok(w)
    }
    /// Stimmungen laden, Namen prüfen und die Schärfe auf ihr Ding stellen
    pub(super) fn set_the_mood(&mut self, a: &Assets) -> Result<()> {
        let file = format!("scenes/{}.toml", self.scene_name);
        self.moods = Moods::load(a)?;
        self.moods.check_env(&self.scene.env).with_context(|| file.clone())?;
        for m in &self.scene.mood {
            self.moods.check(&m.mood).with_context(|| format!("{file}, [[mood]]"))?;
        }
        let on = self.scene.camera.focus_on.clone();
        if !on.is_empty() {
            self.focus_on_name(&on, 0.0).with_context(|| format!("{file}, camera.focus_on"))?;
        }
        Ok(())
    }
    /// Alles aufstellen, was in der Szene steht. Nummern und Schlüssel der einzelnen Dinge, ohne den Bewuchs
    pub(super) fn furnish_scene(&mut self, a: &Assets) -> Result<Vec<(u32, String)>> {
        let mut born = vec![];
        let w = self;
        {
            part!("walls");
            w.load_walls(a)?;
        }
        let things = skald_work::enter("things");
        w.settle_scene();
        for d in w.scene.entity.clone() {
            let at = || d.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
            let id = w.spawn(&d).with_context(|| format!("{}, entity '{}'", at(), d.name))?;
            born.push((id, key(&d)));
        }
        for p in w.scene.place.clone() {
            let first = w.entities.len();
            w.place(&p).with_context(|| format!("{}, [[place]]", p.origin().map_or("".into(), |o| o.to_string())))?;
            // Der Ort aus der Datei, wie bei `[[entity]]`: Ein Spielstand passt auch noch, wenn der Boden sich hebt
            let rows = w.entities.iter().skip(first).zip(&p.rows);
            born.extend(rows.map(|(e, r)| (e.id, key_at(&e.model, r.pos))));
        }
        for (i, d) in w.scene.decal.iter().enumerate() {
            w.check_decal(d).with_context(|| format!("scene {}, [[decal]] no. {}", w.scene_name, i + 1))?;
        }
        w.collect_decals();
        drop(things);
        part!("scatter");
        let mut soil = None;
        for s in w.scene.scatter.clone() {
            let first = w.next;
            w.scatter(a, &s, &mut soil)?;
            w.grown.push((first, w.next));
        }
        Ok(born)
    }
    /// Die Welt vor dem ersten Ding
    pub(super) fn empty(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        let height = match scene.height.as_deref() {
            Some("") => None,
            Some(n) => Some(a.height_map(n).with_context(|| format!("scenes/{name}.toml, height"))?),
            None => a.height.clone(),
        };
        let book = Arc::new(Book::load(a)?);
        let mats = a.materials()?;
        Ok(Self {
            weather: Weather::new(&scene, height.as_deref(), seed).with_context(|| format!("scenes/{name}.toml"))?,
            entities: Default::default(),
            fields: vec![],
            scene_name: name.into(),
            time: 0.0,
            dt: 1.0 / 60.0,
            cam: camera(&scene.camera),
            sight: None,
            moods: Moods::default(),
            cut: true,
            shake: 0.0,
            muted: 0,
            fade: 1.0,
            rng: Rng(seed),
            height,
            phys: Phys::new(Rules::new(&scene.physics)?),
            yard: Yard { impacts: Arc::new(a.impacts()?), ..Default::default() },
            wrecks: Wrecks::new(a.shards()?),
            cloths: Cloths { kinds: a.fabrics_loaded()?, ..Default::default() },
            fx: Fx::default(),
            ui: Ui::new(a.kit.clone()),
            audio: vec![],
            acoustics: scene.sound.space.then(|| Box::new(Acoustics::new(&scene.sound, book.surfaces.clone()))),
            book,
            tape: None,
            stamps: vec![],
            decals: Default::default(),
            water: Arc::new(WaterSet::new(&scene.water)),
            pools: Default::default(),
            zones: vec![],
            grown: vec![],
            flood: None,
            eye: scene.camera.pos,
            seen_from: None,
            drops: vec![],
            events: vec![],
            input: Input::default(),
            last_down: 0,
            desk: a.desk.clone(),
            heard: None,
            story: Default::default(),
            texts: a.texts.clone(),
            memory: Memory::new(a.info.save.remember),
            saves: a.saves.clone(),
            save_info: a.info.save.clone(),
            snap: None,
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
            witness: None,
            ai: Default::default(),
            speech: a.speech()?,
            models: grounds(a, &mats),
            decal_materials: mats.iter().filter(|m| m.1.decal.is_some()).map(|m| m.0.clone()).collect(),
            materials: mats.into_iter().map(|m| m.0).collect(),
            pictures: a.lamp_pictures(),
            chars: HashMap::new(),
            spare: Default::default(),
            next: 1,
            births: None,
            base: None,
            blind: false,
            seen: false,
            scene,
        })
    }
    /// Dreiecke für Wände, an denen Sehstrahlen und Figuren hängen bleiben, gleichzeitig laden
    pub(super) fn load_walls(&mut self, a: &Assets) -> Result<()> {
        let solid: BTreeSet<String> = self.scene.walls().filter(|m| !self.phys.has_mesh(m)).cloned().collect();
        let mut hull: BTreeSet<String> = self.scene.solids("hull").cloned().collect();
        hull.extend(self.scene.physics.hulls.iter().cloned());
        let made: Vec<_> = solid.par_iter().map(|m| a.solid(m)).collect::<Result<_>>()?;
        for (m, t) in solid.into_iter().zip(made) {
            self.phys.meshes.entry(m).or_default().tri = Some(t);
        }
        let faces: Vec<_> = hull.par_iter().map(|m| a.surface(m)).collect::<Result<_>>()?;
        for (m, t) in hull.iter().zip(faces) {
            self.phys.add_hull(m, &t)?;
        }
        Ok(())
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
        lens: c.lens,
        sway: 0.0,
    }
}

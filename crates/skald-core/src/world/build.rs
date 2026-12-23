//! Eine Welt aus ihrer Szene aufbauen: Figuren laden, Boden und Wände anlegen, Dinge hinstellen, Bewuchs verteilen.
use super::{Body, Cloths, Entity, Moods, World, Wrecks, Yard};
use crate::{
    acoustics::Acoustics,
    assets::{Assets, Height},
    audio::book::Book,
    effects::Library,
    flat::Plane,
    fx::Fx,
    input::Input,
    phys::{Phys, Rules},
    save::{Memory, key, key_at},
    scene::{CamDesc, ColliderDesc, Placed, Rng, ScatterDesc, SceneDesc, Surface},
    story::Story,
    ui::Ui,
    weather::Weather,
};
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use rayon::prelude::*;
use skald_asset::MeshInfo;
use skald_render::{Camera, Field, Looks, MaterialDesc, Seed, WaterSet};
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

/// Boden für Bewuchs und die Dinge, aus denen er besteht
pub(super) struct Soil {
    /// Dinge, und Platz eines Feldes mit dem der Kopie darin
    ids: (Vec<u32>, Vec<(usize, usize)>),
    slope: f32,
    surface: Surface,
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
        {
            part!("physics");
            w.tend_trunks(true);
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
        w.open_garage(a)?;
        w.fetch_sprites()?;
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
        drop(things);
        part!("scatter");
        let mut soil = None;
        for s in w.scene.scatter.clone() {
            let first = w.next;
            w.scatter(a, &s, &mut soil)?;
            w.grown.push((first, w.next));
        }
        w.lay_maps(|id, d| born.push((id, key(d))))?;
        Ok(born)
    }
    /// Die Welt vor dem ersten Ding
    pub(super) fn empty(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        let flat = scene.flat.as_ref().map(|f| Box::new(Plane::new(a, f)));
        let height = match (scene.height.as_deref(), &scene.land) {
            // Gelände gibt es nur in 3D
            _ if flat.is_some() => None,
            (_, Some(n)) => Some(Arc::new(Height::of_land(a.land(n)?))),
            (Some(""), _) => None,
            (Some(n), _) => Some(a.height_map(n).with_context(|| format!("scenes/{name}.toml, height"))?),
            _ => a.height.clone(),
        };
        let book = Arc::new(Book::load(a)?);
        let mats = a.materials()?;
        let scape = super::Scape::new(height.as_ref());
        Ok(Self {
            weather: Weather::new(&scene, height.as_deref(), seed).with_context(|| format!("scenes/{name}.toml"))?,
            entities: Default::default(),
            fields: vec![],
            scene_name: name.into(),
            time: 0.0,
            dt: 1.0 / 60.0,
            cam: flat.as_ref().map_or_else(|| camera(&scene.camera), |f| f.eye.camera(&f.desc.canvas)),
            panes: Default::default(),
            sight: None,
            moods: Moods::default(),
            pairs: super::Pairs::load(a)?,
            cut: true,
            shake: 0.0,
            muted: 0,
            fade: 1.0,
            rng: Rng(seed),
            height,
            flat,
            phys: Phys::new(Rules::new(&scene.physics)?),
            yard: Yard { impacts: Arc::new(a.impacts()?), ..Default::default() },
            wrecks: Wrecks::new(a.shards()?),
            cloths: Cloths { kinds: a.fabrics_loaded()?, ..Default::default() },
            fx: Fx::new(scene.flat.is_some()),
            effects: Library::load(a)?,
            ui: Ui::new(a.kit.clone()),
            audio: vec![],
            acoustics: scene.sound.space.then(|| Box::new(Acoustics::new(&scene.sound, book.surfaces.clone()))),
            book,
            tape: None,
            reel: None,
            stamps: vec![],
            water: Arc::new(WaterSet::new(&scene.water)),
            pools: Default::default(),
            zones: vec![],
            scape,
            grown: vec![],
            flood: None,
            eye: scene.camera.pos,
            seen_from: None,
            drops: vec![],
            events: vec![],
            input: Input::default(),
            last_down: 0,
            seat_last: [0; crate::input::SEATS.len()],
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
            figures: Default::default(),
            speech: a.speech()?,
            garage: None,
            models: grounds(a, &mats),
            materials: mats.into_iter().map(|m| m.0).collect(),
            pictures: a.lamp_pictures(),
            chars: HashMap::new(),
            spare: Default::default(),
            next: 1,
            unwired: vec![],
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
    /// `kept` ist der Boden des letzten Bewuchses. Gras, Farn und Steine wachsen meist auf demselben
    pub(super) fn scatter(&mut self, a: &Assets, s: &ScatterDesc, kept: &mut Option<Soil>) -> Result<()> {
        let body = (s.collide > 0.0).then(|| {
            Arc::new(ColliderDesc { shape: "capsule".into(), size: vec![s.collide, 1.2], ..Default::default() })
        });
        if !s.on.is_empty() {
            self.soil(a, s, kept)?;
        }
        let soil = kept.as_ref().filter(|_| !s.on.is_empty()).map(|k| &k.surface);
        let height: Option<Arc<Height>> = self.height.clone();
        let track = self.garage.as_ref().and_then(|g| g.track.clone());
        let all = s.place(height.as_deref(), soil, track.as_ref().map(|t| &t.road));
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
    fn soil(&self, a: &Assets, s: &ScatterDesc, kept: &mut Option<Soil>) -> Result<()> {
        let on = |e: &&Entity| {
            !e.model.is_empty()
                && e.char.is_none()
                && s.on.iter().any(|n| *n == e.name || *n == e.model || e.tags.contains(n))
        };
        let things: Vec<_> = self.entities.iter().filter(on).collect();
        // Auch auf Bewuchs, der selbst nur ein Feld ist, kann etwas wachsen
        let mut grown = vec![];
        for (f, x) in self.fields.iter().enumerate() {
            let on = |q: &Seed| s.on.contains(&x.looks.models[q.kind as usize]);
            grown.extend(x.seeds.iter().enumerate().filter(|(_, q)| on(q)).map(|(k, _)| (f, k)));
        }
        let ids = (things.iter().map(|e| e.id).collect::<Vec<_>>(), grown.clone());
        if kept.as_ref().is_some_and(|k| k.slope == s.max_slope && k.ids == ids) {
            return Ok(());
        }
        let grown: Vec<_> = grown.iter().map(|(f, k)| (&self.fields[*f], &self.fields[*f].seeds[*k])).collect();
        let kind = |f: &'_ Field, q: &Seed| f.looks.models[q.kind as usize].clone();
        let mut models: BTreeSet<String> = things.iter().map(|e| e.model.clone()).collect();
        models.extend(grown.iter().map(|(f, q)| kind(f, q)));
        let load = |m: &String| Ok((m.clone(), a.surface(m)?));
        let faces: HashMap<String, _> = models.par_iter().map(load).collect::<Result<_>>()?;
        let mut parts: Vec<_> = things.iter().map(|e| (faces[&e.model].clone(), e.xform())).collect();
        parts.extend(grown.iter().map(|(f, q)| (faces[&kind(f, q)].clone(), q.xform())));
        *kept = Some(Soil { ids, slope: s.max_slope, surface: Surface::new(parts, s.max_slope) });
        Ok(())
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
        e.body = Some(Body { desc: d.clone(), mass: 0.0, on: true, at: (e.pos, e.rot, e.scale), rode: (e.pos, e.rot) });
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
        lens: c.lens,
        sway: 0.0,
    }
}

use super::{Cloths, Moods, Scape, World, Wrecks, Yard};
use crate::{
    FLAT,
    acoustics::Acoustics,
    assets::Assets,
    audio::book::Book,
    effects::Library,
    flat::Plane,
    fx::Fx,
    input::Input,
    phys::{Phys, Rules},
    save::Memory,
    scene::{CamDesc, Rng, SceneDesc},
    story::Story,
    ui::Ui,
    weather::Weather,
};
use anyhow::{Context, Result, ensure};
use skald_asset::MeshInfo;
use skald_render::{Camera, MaterialDesc, WaterSet};
use skald_work::{Steps, part, rest, through, within};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::Arc,
};

pub(super) fn grounds(
    a: &Assets,
    mats: &[(String, MaterialDesc)],
    scape: Option<&Scape>,
) -> Result<HashMap<String, Arc<MeshInfo>>> {
    let mut all = a.models.clone();
    let parts = scape.iter().flat_map(|s| &s.country.parts).map(|p| &p.model);
    let new: Vec<&String> = parts.filter(|m| !all.contains_key(*m)).collect::<BTreeSet<_>>().into_iter().collect();
    let heads = a.heads(&new)?;
    all.extend(new.into_iter().cloned().zip(heads.into_iter().map(Arc::new)));
    let soils: HashSet<&str> = mats.iter().filter(|m| m.1.special == "terrain").map(|m| &m.0[..]).collect();
    for m in all.values_mut().filter(|_| !soils.is_empty()) {
        let [only] = &m.materials[..] else { continue };
        if soils.contains(&only[..]) {
            Arc::make_mut(m).ground = true;
        }
    }
    Ok(all)
}

impl World {
    pub fn new(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        through(Self::rise(a, name, scene, seed)).map(|w| *w)
    }
    pub async fn rise(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Box<Self>> {
        scene.warnings.iter().for_each(|w| log::warn!("{w}"));
        let mut t = Steps::new();
        let mut w = within("files", Self::lay_out(a, name, scene, seed)).await?;
        rest().await;
        {
            part!("files");
            w.story = Arc::new(Story::load(a)?);
            w.check_effects()?;
        }
        rest().await;
        t.done("files");
        within("characters", w.load_chars(a)).await?;
        t.done("characters");
        let born = w.furnish_scene(a, &mut t).await?;
        w.furnish_yard(None)?;
        w.set_the_mood(a)?;
        w.watch(name, born);
        rest().await;
        w.plan_zones(a);
        w.first_free();
        rest().await;
        within("zones", w.tend_zones_in_pieces(a, true)).await?;
        w.tend_decals();
        rest().await;
        t.done("zones");
        within("physics", w.settle_ground()).await;
        w.begin_water();
        rest().await;
        t.done("physics");
        w.plan_sim(a)?;
        rest().await;
        within("ways", w.plan_nav(a)).await?;
        t.done("ways");
        if t.is_long() {
            log::info!("The world of scene '{name}' was built in {t}");
        }
        Ok(w)
    }
    async fn load_chars(&mut self, a: &Assets) -> Result<()> {
        for n in a.characters()?.into_iter().filter(|_| !FLAT) {
            self.load_char(a, &n)?;
            rest().await;
        }
        Ok(())
    }
    async fn settle_ground(&mut self) {
        if FLAT {
            return;
        }
        self.make_room();
        rest().await;
        self.tend_trunks(true);
        rest().await;
        self.tiles();
        rest().await;
        self.phys.step(1.0 / 60.0, |_, _, _| {});
        rest().await;
    }
    pub fn first_camera(&self) -> Camera {
        self.flat.as_ref().map_or_else(|| camera(&self.scene.camera), |p| p.eye.camera(&p.desc.canvas))
    }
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
    pub(crate) fn empty(a: &Assets, name: &str, scene: SceneDesc, seed: u64) -> Result<Self> {
        through(Self::lay_out(a, name, scene, seed)).map(|w| *w)
    }
    pub(super) async fn lay_out(a: &Assets, name: &str, mut scene: SceneDesc, seed: u64) -> Result<Box<Self>> {
        ensure!(!FLAT || scene.is_flat(), "scenes/{name}.toml has no [canvas], and this program plays 2D scenes only");
        let flat = scene.flat.as_ref().map(|f| Box::new(Plane::new(a, f)));
        rest().await;
        let height = a.soil_of(name, &scene)?;
        scene.under.0 = None;
        rest().await;
        let book = Arc::new(Book::load(a)?);
        rest().await;
        let mats = a.materials()?;
        rest().await;
        let scape = Scape::new(height.as_ref());
        let models = grounds(a, &mats, scape.as_deref())?;
        rest().await;
        let effects = Library::load(a)?;
        rest().await;
        let pairs = super::Pairs::load(a)?;
        rest().await;
        let impacts = Arc::new(a.impacts()?);
        rest().await;
        let wrecks = Wrecks::new(if FLAT { Default::default() } else { a.shards()? });
        rest().await;
        let kinds = a.fabrics_loaded()?;
        rest().await;
        let speech = a.speech()?;
        rest().await;
        let mut desk = a.desk.clone();
        desk.settings.enter(name, &scene.presets, scene.is_flat())?;
        let shades = super::Shades::load(a, &mats);
        rest().await;
        Ok(Box::new(Self {
            weather: Weather::new(&scene, height.as_deref(), seed).with_context(|| format!("scenes/{name}.toml"))?,
            entities: Default::default(),
            fields: vec![],
            scene_name: name.into(),
            asked: Default::default(),
            time: 0.0,
            dt: 1.0 / 60.0,
            cam: flat.as_ref().map_or_else(|| camera(&scene.camera), |f| f.eye.camera(&f.desc.canvas)),
            panes: Default::default(),
            sight: None,
            moods: Moods::default(),
            pairs,
            cut: true,
            shake: 0.0,
            muted: 0,
            fade: 1.0,
            rng: Rng(seed),
            height,
            flat,
            phys: Phys::new(Rules::new(&scene.physics)?),
            yard: Yard { impacts, ..Default::default() },
            wrecks,
            cloths: Cloths { kinds, ..Default::default() },
            fx: Fx::new(scene.flat.is_some()),
            fires: super::Fires::new(super::fires::kinds(&mats, &effects)?),
            effects,
            ui: Ui::new(a.kit.clone()),
            audio: vec![],
            acoustics: (scene.sound.space && !FLAT)
                .then(|| Box::new(Acoustics::new(&scene.sound, book.surfaces.clone()))),
            book,
            tape: None,
            reel: None,
            stamps: vec![],
            mire: Default::default(),
            decals: Default::default(),
            water: Arc::new(WaterSet::new(&scene.water)),
            steps: super::Steps::new(&scene),
            screens: super::Screens::new(&scene),
            pools: Default::default(),
            zones: vec![],
            scape,
            grown: vec![],
            flood: None,
            horizon: Default::default(),
            eye: scene.camera.pos,
            seen_from: None,
            drops: vec![],
            events: vec![],
            input: Input::default(),
            last_down: 0,
            seat_last: [0; crate::input::SEATS.len()],
            desk,
            shelf: a.shelf.clone(),
            heard: None,
            story: Default::default(),
            texts: a.texts.clone(),
            memory: Memory::new(a.info.save.remember),
            saves: a.saves.clone(),
            save_info: a.info.save.clone(),
            game_version: a.info.version.clone(),
            snap: None,
            charts: Default::default(),
            films: super::Films::new(a.packs.clone()),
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
            crowd: Default::default(),
            sim: None,
            tree: Default::default(),
            speech,
            grasps: a.grasps(),
            garage: None,
            models,
            decal_materials: mats.iter().filter(|m| m.1.decal.is_some()).map(|m| m.0.clone()).collect(),
            shades,
            clear_materials: super::shoot::clear_ones(&mats),
            materials: mats.into_iter().map(|m| m.0).collect(),
            pictures: a.lamp_pictures(),
            chars: HashMap::new(),
            spare: Default::default(),
            slots: Default::default(),
            next: 1,
            unwired: vec![],
            others: Default::default(),
            base: None,
            blind: false,
            keys: Default::default(),
            seen: false,
            scene,
        }))
    }
}
fn camera(c: &CamDesc) -> Camera {
    Camera {
        pos: c.pos,
        target: c.target,
        fov: c.fov,
        roll: 0.0,
        focus: if c.focus > 0.0 { c.focus } else { c.pos.distance(c.target) },
        aperture: c.aperture,
        see_through: 0.0,
        see_plants: 0.0,
        lens: c.lens,
        sway: 0.0,
    }
}

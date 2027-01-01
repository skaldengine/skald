use super::{
    AcceptDesc, CamDesc, FireDesc, FlatDesc, KeyLightDesc, MoodDesc, NavDesc, PhysicsDesc, SceneDesc, SceneSound,
    ThingKind,
    file::{Changes, File, things},
    flat::MORE,
    object::{self, Form},
    prefab::Prefabs,
};
use crate::{
    cars::{Assist, model_of},
    channels,
    weather::{SkyDesc, WeatherDesc},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use skald_2d::{
    AirDesc, CanvasDesc, JointDesc, LayerDesc, PoolDesc,
    tiles::{MapDesc, classes, is_drawn},
};
use skald_drive::street::TrafficDesc;
use skald_render::{ComputeDesc, Env, ScreenDesc};
use skald_ui::{
    Folder,
    settings::{Catalog, Presets},
};
use std::collections::BTreeMap;
use toml::{Spanned, de::DeTable};

#[derive(Deserialize, Default)]
#[serde(default)]
struct Head {
    env: Env,
    sky: Option<SkyDesc>,
    weather: Option<WeatherDesc>,
    camera: CamDesc,
    fire: Option<FireDesc>,
    key_light: KeyLightDesc,
    physics: PhysicsDesc,
    mood: Vec<MoodDesc>,
    script: Option<String>,
    height: Option<String>,
    land: Option<String>,
    preload: Vec<String>,
    remember: Option<bool>,
    signals: Vec<String>,
    nav: Option<NavDesc>,
    sound: SceneSound,
    accept: Vec<AcceptDesc>,
    track: Option<String>,
    assist: Option<Assist>,
    traffic: Option<TrafficDesc>,
    canvas: Option<CanvasDesc>,
    layer: Vec<LayerDesc>,
    map: Vec<MapDesc>,
    link: Vec<JointDesc>,
    pool: Vec<PoolDesc>,
    air: Vec<AirDesc>,
    sim: Option<String>,
    compute: Vec<ComputeDesc>,
    screen: Vec<ScreenDesc>,
    presets: Presets,
}
pub const HEAD: [&str; 30] = [
    "env",
    "sky",
    "weather",
    "camera",
    "fire",
    "physics",
    "mood",
    "script",
    "height",
    "land",
    "preload",
    "remember",
    "signals",
    "nav",
    "sound",
    "accept",
    "track",
    "assist",
    "canvas",
    "layer",
    "map",
    "link",
    "pool",
    "air",
    "sim",
    "compute",
    "screen",
    "traffic",
    "key_light",
    "presets",
];

impl SceneDesc {
    pub fn files(a: &Folder, name: &str) -> Vec<String> {
        let mut v = vec![format!("scenes/{name}.toml")];
        v.extend(a.below(&format!("scenes/{name}"), "toml"));
        v
    }
    pub fn load(a: &Folder, name: &str) -> Result<Self> {
        Self::load_with(a, name, &[])
    }
    pub fn load_with(a: &Folder, name: &str, more: &[String]) -> Result<Self> {
        let s = Self::read(a, name, more)?;
        s.verify(a, name)?;
        s.check_flat(name)?;
        s.check_accept(name)?;
        s.check_zones(a, name)?;
        Ok(s)
    }
    pub fn prefab(a: &Folder, name: &str) -> Result<()> {
        Prefabs::new(a).plain(name).map(drop)
    }
    pub fn head(a: &Folder, name: &str) -> Result<Self> {
        let file = format!("scenes/{name}.toml");
        Self::head_in(&file, &a.text(&file)?)
    }
    pub fn head_in(file: &str, text: &str) -> Result<Self> {
        let f = File::new(file, text);
        let mut t = f.table()?;
        ThingKind::ALL.iter().for_each(|k| drop(t.remove(k.key())));
        let mut s = Self::default();
        s.set_head(&f, t)?;
        Ok(s)
    }
    pub(super) fn read(a: &Folder, name: &str, more: &[String]) -> Result<Self> {
        a.check_scene(name)?;
        let (mut s, mut pre, mut sheets) = (Self::default(), Prefabs::new(a), vec![]);
        s.warnings.clone_from(&pre.known.failed);
        let texts = Self::files(a, name).into_iter().map(|file| a.text(&file).map(|text| (file, text)));
        let texts: Vec<(String, String)> = texts.collect::<Result<_>>()?;
        s.text = texts.first().map(|t| t.1.as_str().into()).unwrap_or_default();
        let mut all = vec![];
        for (file, text) in &texts {
            let f = File::new(file, text);
            let t = f.table()?;
            all.push((object::form(&f, &t)?, f, t));
        }
        let new = all.iter().any(|f| f.0 == Form::New);
        for (i, (form, f, mut t)) in all.into_iter().enumerate() {
            let file = &f.name;
            if form == Form::New || (new && form == Form::Either) {
                sheets.push(object::sheet(&f, &mut t, &pre.known)?);
            }
            things(&f, &mut t, &mut s, Changes::default(), &mut pre)?;
            if i == 0 {
                s.set_head(&f, t)?;
                continue;
            }
            let other = |k: &&Spanned<_>| !MORE.contains(&AsRef::<str>::as_ref(k.get_ref()));
            if let Some(k) = t.keys().find(other).or_else(|| t.keys().next().filter(|_| s.flat.is_none())) {
                let (line, k) = (f.line(k.span().start), k.get_ref());
                let known = HEAD.contains(&k.as_ref());
                let why = if known { format!("belongs into scenes/{name}.toml") } else { unknown() };
                bail!("{file}:{line}: '{k}' {why}");
            }
            if let Some(flat) = s.flat.as_mut().filter(|_| !t.is_empty()) {
                flat.add(f.rest(t)?).with_context(|| format!("error in {file}"))?;
            }
        }
        if !sheets.is_empty() {
            object::scene(&mut pre, sheets, &mut s)?;
        }
        s.brought = more.to_vec();
        s.preload.extend_from_slice(more);
        for n in s.preload.iter().chain(&a.info.preload) {
            if a.has(&format!("prefabs/{n}.toml")) {
                pre.plain(n)?;
            }
        }
        for m in s.flat.iter().flat_map(|f| &f.maps) {
            let at = || format!("scene {name}, [[map]] '{}'", m.name);
            let mut all: Vec<String> = m.things.values().filter(|n| !n.is_empty()).cloned().collect();
            if is_drawn(&m.file) {
                let read = |n: &str| -> Result<Vec<u8>> { Ok(skald_files::read(skald_files::within(&a.game, n)?)?) };
                let own = classes(&m.file, &read).with_context(at)?;
                all.extend(own.into_iter().filter(|n| !m.things.contains_key(n)));
            }
            all.iter().try_for_each(|n| pre.plain(n).map(drop)).with_context(at)?;
        }
        s.prefabs = pre.done;
        s.gather_cars(a)?;
        Ok(s)
    }
    fn set_head<'t>(&mut self, f: &File<'t>, t: DeTable<'t>) -> Result<()> {
        if let Some(k) = t.keys().find(|k| !HEAD.contains(&k.get_ref().as_ref())) {
            bail!("{}:{}: '{}' {}", f.name, f.line(k.span().start), k.get_ref(), unknown());
        }
        let h: Head = f.rest(t)?;
        (self.env, self.camera, self.fire) = (h.env, h.camera, h.fire);
        (self.sky, self.weather, self.physics, self.mood, self.accept) =
            (h.sky, h.weather, h.physics, h.mood, h.accept);
        (self.script, self.height, self.preload, self.signals) = (h.script, h.height, h.preload, h.signals);
        self.road = h.track.as_deref().map(model_of).unwrap_or_default();
        (self.track, self.assist, self.sim, self.compute) = (h.track, h.assist, h.sim, h.compute);
        (self.remember, self.nav, self.sound, self.land) = (h.remember, h.nav, h.sound, h.land);
        (self.screen, self.traffic, self.key_light) = (h.screen, h.traffic, h.key_light);
        self.presets = h.presets;
        let flat =
            FlatDesc { layers: h.layer, maps: h.map, joints: h.link, pools: h.pool, airs: h.air, ..Default::default() };
        self.flat = FlatDesc::new(h.canvas, flat).with_context(|| format!("error in {}", f.name))?;
        Ok(())
    }
    fn verify(&self, a: &Folder, name: &str) -> Result<()> {
        if !self.presets.is_empty() {
            Catalog::of(a)?.of_scene(name, &self.presets, self.is_flat())?;
        }
        self.sound.check(&format!("scenes/{name}.toml"))?;
        if let Some(w) = &self.weather {
            w.check().with_context(|| format!("scenes/{name}.toml"))?;
        }
        self.check_physics().with_context(|| format!("scenes/{name}.toml"))?;
        self.key_light.check().with_context(|| format!("scenes/{name}.toml"))?;
        self.nav.iter().try_for_each(|n| n.check(name))?;
        self.traffic.iter().try_for_each(|t| t.check()).with_context(|| format!("scenes/{name}.toml"))?;
        ComputeDesc::check_all(&self.compute).with_context(|| format!("scenes/{name}.toml, [[compute]]"))?;
        ScreenDesc::check_all(&self.screen).with_context(|| format!("scenes/{name}.toml, [[screen]]"))?;
        for (i, w) in self.water.iter().enumerate() {
            if let Some(c) = w.complaint() {
                bail!("scenes/{name}.toml: [[water]] no. {} {c}", i + 1);
            }
            let flat = self.land.is_none() && self.height.as_ref().is_none_or(|h| h.is_empty());
            ensure!(
                w.sea.is_none() || !flat || w.pos.y > 1.0,
                "scenes/{name}.toml: [[water]] no. {} is a sea on flat ground at height 0. Set height = \"none\" for a \
                 sea without a ground, or a height map that lies below it",
                i + 1
            );
        }
        let pics = if self.light.is_empty() { Default::default() } else { a.lamp_pictures() };
        for (i, l) in self.light.iter().enumerate() {
            l.check(&format!("scenes/{name}.toml: [[light]] no. {}", i + 1), false, &pics)?;
        }
        for f in self.fire.iter().chain(self.entity.iter().filter_map(|e| e.fire.as_ref())) {
            channels(&f.channels, &format!("scenes/{name}.toml: fire"))?;
        }
        let mut seen: BTreeMap<&str, String> = BTreeMap::new();
        for e in &self.entity {
            let at = e.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
            let is_old = e.origin.as_ref().is_none_or(|o| o.kind == ThingKind::Entity);
            ensure!(
                !is_old
                    || !e.model.is_empty()
                    || e.character.is_some()
                    || e.collider.is_some()
                    || e.light.is_some()
                    || e.fire.is_some()
                    || e.effect.is_some()
                    || e.ladder.is_some()
                    || e.car.is_some()
                    || e.sprite.is_some()
                    || e.body.is_some()
                    || !e.parts.is_empty()
                    || e.has_own_name()
                    || !e.tags.is_empty(),
                "{at}: an [[entity]] needs model, character, car, sprite, body, light, fire, effect, collider, ladder \
                 or parts. If it only marks a place, give it a name"
            );
            if !e.has_own_name() {
                continue;
            }
            if let Some(o) = seen.insert(&e.name, at.clone()) {
                bail!("{at}: the name '{}' is used twice, the first time in {o}", e.name);
            }
        }
        for p in &self.place {
            let b = &p.base;
            let some = p.models.iter().any(|m| !m.is_empty()) || b.collider.is_some() || b.light.is_some();
            let some = some || b.car.is_some() || b.sprite.is_some() || b.body.is_some() || b.effect.is_some();
            let at = p.origin().map(|o| o.to_string()).unwrap_or_default();
            ensure!(
                some || b.fire.is_some() || p.rows.is_empty(),
                "{at}: [[place]] needs model, sprite, body, light, fire, effect or collider"
            );
        }
        Ok(())
    }
}
fn unknown() -> String {
    let things = ThingKind::ALL.map(|k| k.key()).join(", ");
    format!("does not exist. Allowed: {}, {things}", HEAD.join(", "))
}

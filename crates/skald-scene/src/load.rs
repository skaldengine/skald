//! Eine Szene aus ihren Dateien zusammensetzen: `scenes/<name>.toml`, dann alles in `scenes/<name>/` nach Namen sortiert.
use super::{
    AcceptDesc, CamDesc, FireDesc, MoodDesc, NavDesc, PhysicsDesc, SceneDesc, SceneSound, ThingKind,
    file::{Changes, File, things},
    prefab::Prefabs,
};
use crate::{
    cars::{Assist, model_of},
    weather::{SkyDesc, WeatherDesc},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use skald_render::Env;
use skald_ui::Folder;
use std::collections::BTreeMap;
use toml::de::DeTable;

/// Was nur in der Hauptdatei steht
#[derive(Deserialize, Default)]
#[serde(default)]
struct Head {
    env: Env,
    sky: Option<SkyDesc>,
    weather: Option<WeatherDesc>,
    camera: CamDesc,
    fire: Option<FireDesc>,
    physics: PhysicsDesc,
    mood: Vec<MoodDesc>,
    script: Option<String>,
    height: Option<String>,
    preload: Vec<String>,
    remember: Option<bool>,
    nav: Option<NavDesc>,
    sound: SceneSound,
    accept: Vec<AcceptDesc>,
    track: Option<String>,
    assist: Option<Assist>,
}
pub const HEAD: [&str; 16] = [
    "env", "sky", "weather", "camera", "fire", "physics", "mood", "script", "height", "preload", "remember", "nav",
    "sound", "accept", "track", "assist",
];

impl SceneDesc {
    /// Die Dateien einer Szene in der Reihenfolge, in der sie gelesen werden, Pfade im Ordner des Spiels
    pub fn files(a: &Folder, name: &str) -> Vec<String> {
        let mut v = vec![format!("scenes/{name}.toml")];
        v.extend(a.below(&format!("scenes/{name}"), "toml"));
        v
    }
    pub fn load(a: &Folder, name: &str) -> Result<Self> {
        let s = Self::read(a, name)?;
        s.verify(a, name)?;
        s.check_accept(name)?;
        s.check_zones(a, name)?;
        Ok(s)
    }
    /// Nur die Hauptdatei ohne ihre Dinge: Licht, Kamera, Boden
    pub fn head(a: &Folder, name: &str) -> Result<Self> {
        let file = format!("scenes/{name}.toml");
        let text = a.text(&file)?;
        let f = File::new(&file, &text);
        let mut t = f.table()?;
        ThingKind::ALL.iter().for_each(|k| drop(t.remove(k.key())));
        let mut s = Self::default();
        s.set_head(&f, t)?;
        Ok(s)
    }
    /// Ohne zu prüfen, ob alles zusammenpasst
    pub(super) fn read(a: &Folder, name: &str) -> Result<Self> {
        let (mut s, mut pre) = (Self::default(), Prefabs::new(a));
        for (i, file) in Self::files(a, name).iter().enumerate() {
            let text = a.text(file)?;
            let f = File::new(file, &text);
            let mut t = f.table()?;
            things(&f, &mut t, &mut s, Changes::default(), &mut pre)?;
            if i == 0 {
                s.set_head(&f, t)?;
            } else if let Some(k) = t.keys().next() {
                let (line, k) = (f.line(k.span().start), k.get_ref());
                let known = HEAD.contains(&k.as_ref());
                let why = if known { format!("belongs into scenes/{name}.toml") } else { unknown() };
                bail!("{file}:{line}: '{k}' {why}");
            }
        }
        // Was nur das Skript hinstellt
        for n in s.preload.iter().chain(&a.info.preload) {
            if a.has(&format!("prefabs/{n}.toml")) {
                pre.plain(n)?;
            }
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
        (self.script, self.height, self.preload) = (h.script, h.height, h.preload);
        self.road = h.track.as_deref().map(model_of).unwrap_or_default();
        (self.track, self.assist) = (h.track, h.assist);
        (self.remember, self.nav, self.sound) = (h.remember, h.nav, h.sound);
        Ok(())
    }
    fn verify(&self, a: &Folder, name: &str) -> Result<()> {
        self.sound.check(&format!("scenes/{name}.toml"))?;
        if let Some(w) = &self.weather {
            w.check().with_context(|| format!("scenes/{name}.toml"))?;
        }
        self.check_physics().with_context(|| format!("scenes/{name}.toml"))?;
        self.nav.iter().try_for_each(|n| n.check(name))?;
        for (i, w) in self.water.iter().enumerate() {
            if let Some(c) = w.complaint() {
                bail!("scenes/{name}.toml: [[water]] no. {} {c}", i + 1);
            }
        }
        let pics = if self.light.is_empty() { Default::default() } else { a.lamp_pictures() };
        for (i, l) in self.light.iter().enumerate() {
            l.check(&format!("scenes/{name}.toml: [[light]] no. {}", i + 1), false, &pics)?;
        }
        let mut seen: BTreeMap<&str, String> = BTreeMap::new();
        for e in &self.entity {
            let at = e.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
            ensure!(
                !e.model.is_empty()
                    || e.character.is_some()
                    || e.collider.is_some()
                    || e.light.is_some()
                    || e.fire.is_some()
                    || e.effect.is_some()
                    || e.ladder.is_some()
                    || e.car.is_some(),
                "{at}: [[entity]] '{}' needs model, character, car, light, fire, effect, collider or ladder",
                e.name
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
            let some =
                b.car.is_some() || p.models.iter().any(|m| !m.is_empty()) || b.collider.is_some() || b.light.is_some();
            let at = p.origin().map(|o| o.to_string()).unwrap_or_default();
            ensure!(
                some || b.fire.is_some() || b.effect.is_some() || p.rows.is_empty(),
                "{at}: [[place]] needs model, light, fire, effect or collider"
            );
        }
        Ok(())
    }
}
fn unknown() -> String {
    let things = ThingKind::ALL.map(|k| k.key()).join(", ");
    format!("does not exist. Allowed: {}, {things}", HEAD.join(", "))
}

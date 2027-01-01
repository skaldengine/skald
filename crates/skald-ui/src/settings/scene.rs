use super::{Catalog, Settings, Val, option::unknown};
use anyhow::{Context, Result, ensure};
use skald_render::PRESETS;
use std::{collections::BTreeMap, sync::Arc};

const WHOLE: &str = "graphics.texture_memory";

pub type Presets = BTreeMap<String, BTreeMap<String, Val>>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfScene {
    pub name: String,
    levels: [BTreeMap<String, Val>; PRESETS.len()],
}
impl OfScene {
    pub(super) fn get(&self, level: usize, key: &str) -> Option<&Val> {
        self.levels[level].get(key)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Player,
    Card,
    Scene,
    Game,
    Engine,
}
impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Card => "card",
            Self::Scene => "scene",
            Self::Game => "game",
            Self::Engine => "engine",
        }
    }
}

impl Catalog {
    pub fn of_scene(&self, name: &str, told: &Presets, flat: bool) -> Result<OfScene> {
        let mut s = OfScene::default();
        for (quality, own) in told {
            let at = || format!("scenes/{name}.toml, [presets.{quality}]");
            let level = PRESETS.iter().position(|p| p == quality);
            let missing = || format!("There is no quality '{quality}', only {}", PRESETS.join(", "));
            let level = level.with_context(missing).with_context(|| format!("scenes/{name}.toml"))?;
            for (key, v) in own {
                let v = self.fit_scene(key, v, flat).with_context(at)?;
                s.levels[level].insert(key.clone(), v);
            }
        }
        if s != OfScene::default() {
            s.name = name.into();
        }
        Ok(s)
    }
    fn fit_scene(&self, key: &str, v: &Val, flat: bool) -> Result<Val> {
        let o = self.get(key).with_context(|| unknown(key))?;
        ensure!(
            !o.presets.is_empty(),
            "'{key}' does not belong to a quality, so a scene cannot change it. Its default for the whole game goes to \
             [defaults] in settings.toml"
        );
        ensure!(
            key != WHOLE,
            "'{key}' is a share of the graphics card that all scenes use together. It goes to the same table in \
             settings.toml"
        );
        ensure!(!flat || o.part != "3d", "'{key}' does nothing in a 2D scene. Leave it out");
        o.fit(v.clone()).map_err(anyhow::Error::msg)
    }
}
impl Settings {
    pub fn enter(&mut self, scene: &str, told: &Presets, flat: bool) -> Result<()> {
        self.scene = if told.is_empty() { Arc::default() } else { self.catalog.of_scene(scene, told, flat)?.into() };
        Ok(())
    }
    pub fn source(&self, key: &str) -> Source {
        if key == super::PRESET {
            return match self.custom() || !self.is_open() {
                true => Source::Player,
                false if self.saved.guess => Source::Card,
                false => self.catalog.source(key, None),
            };
        }
        if self.chosen(key) { Source::Player } else { self.default_source(key) }
    }
    pub fn default_source(&self, key: &str) -> Source {
        let level = self.level();
        let own = self.scene.get(level, key).map(|_| Source::Scene);
        own.unwrap_or_else(|| self.catalog.source(key, Some(level)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const WATER: &str = "graphics.water";
    const MIRROR: &str = "graphics.reflections";

    fn told(text: &str) -> Presets {
        toml::from_str(text).unwrap()
    }
    fn enter(s: &mut Settings, text: &str) {
        s.enter("track", &told(text), false).unwrap();
    }
    fn game() -> Settings {
        let options = "[presets.high]\n'graphics.reflections' = 'low'\n'graphics.fog' = 'low'";
        Settings::of_text("", options).unwrap()
    }
    fn is(s: &Settings, key: &str, value: &str, from: Source) {
        assert_eq!((s.get(key), s.source(key)), (value.into(), from), "{key}");
    }

    #[test]
    fn the_player_counts_more_than_the_scene_and_the_scene_more_than_the_game() {
        let mut s = game();
        is(&s, WATER, "high", Source::Engine);
        is(&s, MIRROR, "low", Source::Game);
        enter(&mut s, "[high]\n'graphics.reflections' = 'medium'\n[low]\n'graphics.water' = 'high'");
        is(&s, MIRROR, "medium", Source::Scene);
        is(&s, "graphics.fog", "low", Source::Game);
        assert_eq!((s.get("graphics.preset"), s.scene.name.as_str()), ("high".into(), "track"));
        assert_eq!(s.quality().reflections, skald_render::Quality::preset("medium").unwrap().reflections);
        assert_eq!(s.with_preset("low").get(WATER), "high".into());
        s.set(MIRROR, "ultra".into()).unwrap();
        is(&s, MIRROR, "ultra", Source::Player);
        assert_eq!((s.default_value(MIRROR), s.default_source(MIRROR)), ("medium".into(), Source::Scene));
        s.reset(MIRROR);
        enter(&mut s, "");
        is(&s, MIRROR, "low", Source::Game);
        assert!(s.scene.name.is_empty() && s.saved.is_empty());
    }
    #[test]
    fn what_a_player_chose_stays_also_if_it_was_the_default_there() {
        let mut s = Settings::builtin();
        s.set(MIRROR, "high".into()).unwrap();
        assert_eq!(s.get("graphics.preset"), "high".into());
        let mut read = Settings::builtin();
        assert!(read.take(&s.text().unwrap()).is_empty());
        for s in [&mut s, &mut read] {
            enter(s, "[high]\n'graphics.reflections' = 'medium'");
            is(s, MIRROR, "high", Source::Player);
            is(s, "graphics.preset", "custom", Source::Player);
        }
    }
    #[test]
    fn a_scene_is_never_written_into_the_settings_of_the_player() {
        let mut s = game();
        s.set("graphics.preset", "high".into()).unwrap();
        s.set(WATER, "low".into()).unwrap();
        let before = s.text().unwrap();
        enter(&mut s, "[high]\n'graphics.reflections' = 'medium'\n'graphics.water' = 'low'");
        assert_eq!((s.text().unwrap(), s.get("graphics.preset")), (before, "high".into()));
    }
    #[test]
    fn a_guess_and_a_default_of_the_game_are_told_apart() {
        let mut s = Settings::of_text("", "[defaults]\n'graphics.preset' = 'low'\n'picture.motion_blur' = 30").unwrap();
        is(&s, "graphics.preset", "low", Source::Game);
        assert_eq!(s.source("picture.motion_blur"), Source::Game);
        assert_eq!((s.source("picture.gamma"), s.source(WATER)), (Source::Engine, Source::Engine));
        s.guess("medium");
        is(&s, "graphics.preset", "medium", Source::Card);
        s.set("graphics.preset", "medium".into()).unwrap();
        is(&s, "graphics.preset", "medium", Source::Player);
    }
    #[test]
    fn what_a_scene_cannot_say_is_explained() {
        let c = Catalog::builtin();
        let bad = |text: &str, flat: bool| format!("{:#}", c.of_scene("wood", &told(text), flat).unwrap_err());
        let all = [
            ("[best]\n'graphics.water' = 'low'", "There is no quality 'best', only low, medium"),
            ("[high]\n'graphics.watr' = 'low'", "There is no option 'graphics.watr'"),
            ("[high]\n'graphics.water' = 'soup'", "'graphics.water' cannot be 'soup'. Allowed: low"),
            ("[high]\n'picture.gamma' = 1", "[defaults] in settings.toml"),
            ("[high]\n'graphics.upscaler' = 'x'", "does not belong to a quality"),
            ("[high]\n'graphics.texture_memory' = 60", "all scenes use together"),
        ];
        for (text, why) in all {
            let said = bad(text, false);
            assert!(said.starts_with("scenes/wood.toml") && said.contains(why), "{said}");
        }
        assert!(bad("[high]\n'graphics.water' = 'low'", true).contains("does nothing in a 2D scene"));
        assert_eq!(c.of_scene("wood", &told("[high]"), false).unwrap(), OfScene::default());
    }
}

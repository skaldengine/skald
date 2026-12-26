use super::{Package, Packages, files, is_hidden};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const FOLDER: &str = "example";
const ONLY_IN_A_GAME: [&str; 41] = [
    "anims",
    "biomes",
    "bots",
    "breakables",
    "breakables.toml",
    "calm.toml",
    "characters",
    "effects",
    "fonts",
    "game.toml",
    "impacts.toml",
    "lands",
    "lights",
    "luts",
    "materials",
    "materials.toml",
    "models",
    "motions",
    "music",
    "net",
    "net.toml",
    "packages",
    "pictures.toml",
    "playtest.toml",
    "prefabs",
    "scenes",
    "settings.toml",
    "shaders",
    "sims",
    "sound",
    "sound.toml",
    "sounds",
    "speech",
    "sprites",
    "surfaces.toml",
    "textures",
    "tracks",
    "ui",
    "ui.toml",
    "voice",
    "worlds",
];

fn is_lent(rel: &str) -> bool {
    let top = rel.split('/').next().unwrap_or_default();
    !is_hidden(Path::new(rel)) && !ONLY_IN_A_GAME.contains(&top)
}
impl Packages {
    pub fn owner_of_example(&self, scene: &str) -> Option<&Package> {
        let name = scene.split_once('/')?.0;
        self.list.iter().find(|p| p.info.name == name).filter(|_| self.is_example(scene))
    }
    pub fn staged(&self, scene: &str) -> Self {
        let dir = self.owner_of_example(scene).map(|p| p.dir.join(FOLDER));
        Self { stage: dir.filter(|d| d.is_dir()), ..self.clone() }
    }
    pub fn lent(&self, rel: &str) -> Option<PathBuf> {
        let dir = self.stage.as_ref().filter(|_| is_lent(rel))?;
        files::within(dir, rel).ok().filter(|p| files::exists(p))
    }
    pub fn lent_in(&self, dir: &str) -> Vec<PathBuf> {
        let Some(stage) = self.stage.as_ref().filter(|_| is_lent(dir)) else { return vec![] };
        let mut all = files::list(stage.join(dir));
        all.retain(|p| p.strip_prefix(stage).is_ok_and(|p| !is_hidden(p)));
        all
    }
    pub fn all_lent(&self) -> Vec<String> {
        self.on_stage().into_iter().filter(|f| is_lent(f)).collect()
    }
    pub fn not_lent(&self) -> Vec<String> {
        let top = |f: String| f.split_once('/').map_or(f.clone(), |d| format!("{}/", d.0));
        let all = self.on_stage().into_iter().filter(|f| !is_lent(f)).map(top);
        Vec::from_iter(all.collect::<BTreeSet<_>>())
    }
    fn on_stage(&self) -> Vec<String> {
        let Some(stage) = &self.stage else { return vec![] };
        let name = |p: PathBuf| Some(p.strip_prefix(stage).ok()?.to_str()?.replace('\\', "/"));
        let all = files::walk(stage).into_iter().filter_map(name);
        all.filter(|f| !is_hidden(Path::new(f))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use std::collections::BTreeMap;

    fn packages(place: &Scratch) -> Packages {
        let wanted: BTreeMap<_, _> = toml::from_str("lamps = \"1\"").unwrap();
        Packages::load(&place.0, &place.0.join("game"), &wanted).unwrap()
    }
    fn place(name: &str) -> Scratch {
        let place = Scratch::new(name);
        place.put("game/game.toml", "").put("game/quests/own.toml", "game").put("game/items.toml", "game");
        place
            .put("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n")
            .put("packages/lamps/scenes/demo.toml", "")
            .put("packages/lamps/quests/lamp.toml", "package")
            .put("packages/lamps/example/quests/lamp.toml", "example")
            .put("packages/lamps/example/quests/own.toml", "example")
            .put("packages/lamps/example/items.toml", "example")
            .put("packages/lamps/example/facts.toml", "example")
            .put("packages/lamps/example/ui.toml", "example")
            .put("packages/lamps/example/effects/glow.toml", "example");
        place
    }
    #[test]
    fn only_the_scene_of_the_package_sees_its_example() {
        let place = place("stage");
        let plain = packages(&place);
        let read = |p: &Packages, rel: &str| std::fs::read_to_string(p.path(rel).unwrap()).ok();
        let of = |text: &str| Some(text.to_string());
        for p in [&plain, &plain.staged("start"), &plain.staged("lamps/none"), &plain.staged("other/demo")] {
            assert_eq!((read(p, "facts.toml"), read(p, "quests/lamp.toml")), (None, of("package")));
            assert!(p.all_lent().is_empty() && p.not_lent().is_empty());
        }
        let staged = plain.staged("lamps/demo");
        assert_eq!(read(&staged, "facts.toml"), of("example"));
        assert_eq!(read(&staged, "quests/lamp.toml"), of("example"));
        assert_eq!([read(&staged, "quests/own.toml"), read(&staged, "items.toml")], [of("game"), of("game")]);
        assert_eq!(staged.list("quests", "toml"), ["lamp", "own"]);
        assert!(staged.staged("start").stage.is_none());
    }
    #[test]
    fn what_only_works_in_a_game_is_named_and_not_read() {
        let place = place("stage-not");
        let staged = packages(&place).staged("lamps/demo");
        assert_eq!(staged.not_lent(), ["effects/", "ui.toml"]);
        assert_eq!(staged.all_lent(), ["facts.toml", "items.toml", "quests/lamp.toml", "quests/own.toml"]);
        assert!(staged.lent("ui.toml").is_none() && staged.lent_in("effects").is_empty());
        assert!(!staged.path("ui.toml").unwrap().exists() && staged.list("effects", "toml").is_empty());
        assert!(staged.lent("../package.toml").is_none() && staged.lent("quests/../../package.toml").is_none());
    }
}

use crate::{Lock, files, lock, moved};
use std::{collections::BTreeSet, path::Path};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    Module,
    Effect,
}

pub fn named(game: &Path) -> BTreeSet<String> {
    let read = |file: &str| files::read_to_string(game.join(file)).unwrap_or_default();
    let head = read("game.toml").parse::<toml::Table>().unwrap_or_default();
    let asked = head.get("packages").and_then(|p| p.as_table()).into_iter().flat_map(|p| p.keys().cloned());
    let locked = Lock::parse(&read(lock::FILE)).map(|l| l.package).unwrap_or_default();
    asked.chain(locked.into_iter().map(|l| l.name)).collect()
}
pub fn lacks(game: &Path, has: impl Fn(Thing, &str) -> bool) -> BTreeSet<String> {
    let there = named(game);
    let own = |p: &Path| p.strip_prefix(game).is_ok_and(|rel| !rel.starts_with("packages"));
    let text = |p: &Path| p.extension().is_some_and(|x| x == "toml" || x == "luau");
    let mut out = BTreeSet::new();
    for file in files::walk(game).iter().filter(|p| text(p) && own(p) && files::Workspace::is_source(game, p)) {
        let Ok(all) = files::read_to_string(file) else { continue };
        let rel = file.strip_prefix(game).unwrap_or(file);
        if !there.contains("cars") && drives(rel, &all) {
            out.insert("cars".into());
        }
        for (thing, name) in all.lines().flat_map(asked) {
            let package = match thing {
                Thing::Module => moved::of_module(name),
                Thing::Effect if is_own(game, name) => None,
                Thing::Effect => moved::of_effect(name),
            };
            out.extend(package.filter(|p| !there.contains(*p) && !has(thing, name)).map(String::from));
        }
    }
    out
}
fn drives(file: &Path, text: &str) -> bool {
    let of = |dir: &str| file.starts_with(dir);
    let script = file.extension().is_some_and(|x| x == "luau");
    let says = |line: &str| {
        let line = line.trim_start();
        let key = |k: &str| line.strip_prefix(k).is_some_and(|rest| rest.trim_start().starts_with("= \""));
        match script {
            true => line.contains("spawn(") && line.contains("car = \"") && !line.starts_with("--"),
            false => key("car") || of("scenes") && key("track"),
        }
    };
    of("cars") || of("tracks") || (script || of("scenes") || of("prefabs")) && text.lines().any(says)
}
fn is_own(game: &Path, effect: &str) -> bool {
    [format!("effects/{effect}.toml"), format!("shaders/{effect}.slang")].iter().any(|f| files::exists(game.join(f)))
}
fn asked(line: &str) -> Vec<(Thing, &str)> {
    let line = line.split("--").next().unwrap_or_default().trim_start();
    if line.starts_with('#') {
        return vec![];
    }
    let modules = after(line, "require").into_iter().map(|n| (Thing::Module, n));
    let effects = ["fx:play", "effect"].into_iter().flat_map(|word| after(line, word)).map(|n| (Thing::Effect, n));
    modules.chain(effects).collect()
}
fn after<'a>(line: &'a str, word: &str) -> Vec<&'a str> {
    let quotes = ['"', '\''];
    let quoted = |rest: &'a str| {
        let rest = rest.trim_start_matches([' ', '(', '=']).strip_prefix(quotes)?;
        rest.split_once(quotes).map(|(name, _)| name)
    };
    line.split(word).skip(1).filter_map(quoted).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    fn missing(s: &Scratch) -> Vec<String> {
        lacks(&s.0, |_, name| name == "skald/story").into_iter().collect()
    }

    #[test]
    fn an_old_game_says_which_packages_it_needs() {
        let s = Scratch::new("lacks");
        s.put("game.toml", "title = \"G\"\n").put("scripts/start.luau", "local p = require('skald/platformer')\n");
        assert_eq!(missing(&s), ["platformer"]);
        s.put("scenes/start.toml", "[[entity]]\neffect = \"portal\" # glows\n");
        assert_eq!(missing(&s), ["effects", "platformer"]);
        s.put("game.toml", "title = \"G\"\n[packages]\nplatformer = \"0.1\"\neffects = \"0.1\"\n");
        assert!(missing(&s).is_empty());
    }
    #[test]
    fn a_game_with_cars_needs_them_switched_on() {
        for (file, text) in [
            ("scenes/a.toml", "track = \"ring\"\n"),
            ("scenes/a.toml", "[[entity]]\ncar = \"gt\"\n"),
            ("scripts/a.luau", "local e = world:spawn({ car = \"gt\" })\n"),
            ("cars/kart.toml", "preset = \"kart\"\n"),
        ] {
            let s = Scratch::new("lacks-cars");
            s.put("game.toml", "title = \"G\"\n").put(file, text);
            assert_eq!(missing(&s), ["cars"], "{file}: {text}");
            s.put("game.toml", "title = \"G\"\n[packages]\ncars = \"0.1\"\n");
            assert!(missing(&s).is_empty());
        }
        let s = Scratch::new("lacks-no-cars");
        s.put("game.toml", "title = \"G\"\n").put("scenes/a.toml", "[[entity]]\ncart = \"a\"\n");
        s.put("sound/a.toml", "track = \"one\"\n").put("scripts/a.luau", "local a = { car = \"gt\" }\n");
        assert!(missing(&s).is_empty());
    }
    #[test]
    fn what_the_engine_or_the_game_has_needs_no_package() {
        let s = Scratch::new("lacks-nothing");
        s.put("game.toml", "title = \"G\"\n").put("effects/portal.toml", "").put("shaders/dissolve.slang", "");
        s.put("scripts/a.luau", "-- require(\"skald/platformer\")\nrequire \"skald/story\"\nfx:play(\"portal\")\n");
        s.put("scenes/a.toml", "sprite = { effect = \"dissolve\" }\n# effect = \"magic\"\n");
        s.put("scripts/b.luau", "audio:play(\"heal\")\nlocal act = \"shield\"\n");
        s.put("packages/own/scripts/init.luau", "require(\"skald/platformer\")\n");
        s.put("cache/old/a.luau", "require(\"skald/platformer\")\n");
        assert!(missing(&s).is_empty());
        s.put("scripts/c.luau", "if hit then fx:play( 'slash_sword', { pos = p }) end\n");
        assert_eq!(missing(&s), ["effects"]);
    }
}

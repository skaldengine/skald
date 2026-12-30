use super::{Errors, places::places, sounds::Sounds};
use crate::{
    engine::idle,
    tools::crew::{self, Seat, usual},
};
use anyhow::{Result, ensure};
use skald_core::{
    assets::{Assets, Load},
    scene::SceneDesc,
    script::Game,
    world::AudioCmd,
};

pub fn models(a: &mut Assets, all: bool, err: &mut Errors) -> bool {
    let (mats, read) = match a.materials() {
        Ok(m) => (m, true),
        Err(e) => {
            err.insert(format!("{e:#}"));
            (vec![], false)
        }
    };
    err.extend(mats.iter().filter_map(|(n, d)| skald_render::fits(n, d).err()).map(|e| format!("{e:#}")));
    if all && !mats.is_empty() {
        let miss = a.all_models().and_then(|m| a.lacks(&m)).unwrap_or_default();
        if !miss.is_empty() {
            err.extend(miss.iter().map(|m| format!("Missing: {m}")));
            return false;
        }
    }
    let r = a
        .all_models()
        .and_then(|m| Ok(m.into_iter().chain(a.told_models()?).collect()))
        .and_then(|m| if mats.is_empty() { Ok(m) } else { a.ready(&m).map(|_| m) })
        .and_then(|m| a.load_infos(&m));
    if let Err(e) = r {
        err.insert(format!("{e:#}"));
        return false;
    }
    for (n, i) in &a.models {
        for m in i.materials.iter().filter(|m| read && !mats.iter().any(|x| x.0 == **m)) {
            err.insert(format!("Model '{n}' needs material '{m}', which is missing in materials.toml"));
        }
    }
    true
}
pub fn hints(a: &Assets) -> Vec<String> {
    let all = a.list("scenes", "toml").into_iter().filter_map(|s| SceneDesc::load(a, &s).ok());
    let all: Errors = all.flat_map(|s| s.warnings).collect();
    all.into_iter().map(|w| format!("Hint: {w}")).collect()
}
pub fn scenes(a: &Assets, sounds: &Sounds, err: &mut Errors) {
    let all = a.list("scenes", "toml");
    err.extend(needed(a, &all));
    match a.impacts() {
        Ok(i) => i.sounds().for_each(|n| sounds.check(n, "impacts.toml", err)),
        Err(e) => drop(err.insert(format!("{e:#}"))),
    }
    let runs: Vec<(Vec<String>, Vec<String>)> = crew::all(&a.played(), usual(), |s, seat| {
        let mut played = vec![];
        let wrong = play(a, s, seat, &mut played).unwrap_or_else(|e| vec![format!("Scene '{s}': {e:#}")]);
        (wrong, played)
    });
    for (wrong, played) in runs {
        err.extend(wrong);
        played.iter().for_each(|n| sounds.check(n, "Script", err));
    }
}
fn needed(a: &Assets, all: &[String]) -> Vec<String> {
    let (own, brought): (Vec<_>, Vec<_>) = all.iter().partition(|s| !a.packs.is_example(s));
    let lacks = |s: &String| a.needs(Some(s)).err().map(|e| format!("{e:#}"));
    let same = if a.info.load == Load::All { own.first().map(|s| lacks(s)) } else { None };
    let told = own.into_iter().map(|s| (s, same.clone().unwrap_or_else(|| lacks(s))));
    let told = told.chain(brought.into_iter().map(|s| (s, lacks(s))));
    told.filter_map(|(s, e)| Some(format!("Scene '{s}': {}", e?))).collect()
}
fn is_defined(g: &Game, name: &str) -> bool {
    g.world.borrow().book.sound.get(name).is_some_and(|r| !r.files.is_empty())
}
fn unhurt(g: &Game) -> Result<Vec<String>> {
    let mortals = g.script.json("return require('skald/ai/blows').mortals()")?;
    let world = g.world.borrow();
    let figures = mortals.as_array().into_iter().flatten().filter_map(|id| world.get(id.as_f64()? as u32));
    let without = figures.filter_map(|e| Some((e, e.char.as_ref().filter(|c| c.desc.hurt.is_empty())?)));
    Ok(without
        .map(|(e, c)| {
            format!(
                "no blow can hit '{}', because its character has no hurt. Write into characters/{}.toml, with bones \
                 of the figure: hurt = [[\"hips\", \"chest\", 0.2], [\"chest\", \"head\", 0.17]]",
                e.name, c.name
            )
        })
        .collect())
}
fn play(a: &Assets, scene: &str, seat: &mut Seat, played: &mut Vec<String>) -> Result<Vec<String>> {
    let mut g = Game::new(a, scene, Default::default())?;
    seat.loaded();
    let flaws = g.world.borrow().ai.nav.as_ref().map(|n| n.flaws(&g.world.borrow())).unwrap_or_default();
    ensure!(flaws.is_empty(), "{}", flaws.join("; "));
    for _ in 0..180 {
        g.tick(a, idle(), [1920, 1080])?;
        let orders = std::mem::take(&mut g.world.borrow_mut().audio);
        played.extend(orders.into_iter().filter_map(|c| match c {
            AudioCmd::Play { name, .. } | AudioCmd::Loop { name, .. } if !is_defined(&g, &name) => Some(name),
            _ => None,
        }));
    }
    let mut wrong = places(a, &g, scene)?;
    let harmless = g.script.json("return require('skald/ai/blows').told()")?;
    let harmless = harmless.as_array().into_iter().flatten().filter_map(|t| t.as_str());
    wrong.extend(harmless.map(|t| format!("Scene '{scene}': {t}")));
    wrong.extend(unhurt(&g)?.into_iter().map(|t| format!("Scene '{scene}': {t}")));
    wrong.extend(g.script.faults().into_iter().map(|f| format!("Scene '{scene}': {f}")));
    Ok(wrong)
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::files::Workspace;
    use std::fs;

    #[test]
    fn asking_once_for_all_scenes_says_the_same_as_every_scene_alone() {
        let dir = std::env::temp_dir().join(format!("skald-needed-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let put = |f: &str, t: &str| {
            let p = dir.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, t).unwrap();
        };
        put("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#);
        put("games/t/materials.toml", "");
        for s in ["one", "two", "three"] {
            put(&format!("games/t/scenes/{s}.toml"), "");
        }
        let mut told = vec![];
        for load in ["all", "scene"] {
            put("games/t/game.toml", &format!("title = \"t\"\nstart = \"one\"\nload = \"{load}\"\n"));
            for two in ["", "[[zone]]\nscene = \"three\"\nsize = [2, 2]\n", "preload = [\"nothing\"]\n", "wrong = 1\n"]
            {
                put("games/t/scenes/two.toml", two);
                let a = Assets::open(&Workspace::flat(&dir), "t").unwrap();
                let all = a.list("scenes", "toml");
                let alone = |s: &String| Some(format!("Scene '{s}': {:#}", a.needs(Some(s)).err()?));
                let alone: Vec<String> = all.iter().filter_map(alone).collect();
                assert_eq!(needed(&a, &all), alone, "{load}, {two}");
                told.push(alone.len());
            }
        }
        assert_eq!([told[0], told[1], told[3]], [0, 0, 3], "{told:?}");
        assert_eq!([told[4], told[5], told[7]], [0, 0, 1], "{told:?}");
        fs::remove_dir_all(&dir).ok();
    }
}

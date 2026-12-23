//! `skald land sketch`: der Satz wird zur Datei, die Böden und der Wald kommen aus dem, was das Spiel schon hat.
use super::start::start;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::assets::Assets;
use skald_land::tools::sketch::{Stock, sketch as write};
use std::path::Path;

/// Der erste Name, in dem eines der Wörter steht. Die Wörter sind nach Eignung geordnet
fn find<'a>(all: &'a [String], words: &[&str]) -> Option<&'a String> {
    words.iter().find_map(|w| all.iter().find(|n| *n == w).or_else(|| all.iter().find(|n| n.contains(w))))
}
pub(super) fn every(all: &[String], words: &[&str]) -> Vec<String> {
    all.iter().filter(|n| words.iter().any(|w| n.contains(w))).take(4).cloned().collect()
}
/// Ein Wald aus den Modellen des Spiels. `None`: Es hat keine Bäume
fn wood(models: &[String]) -> Option<String> {
    let trees = every(models, &["tree", "pine", "fir", "spruce", "oak", "birch", "beech"]);
    if trees.is_empty() {
        return None;
    }
    let mut s = format!(
        "# Written by `skald land sketch` with the models of this game. All keys: skald docs biomes\n[[plant]]\nname = \
         \"tree\"\nmodels = {trees:?}\nspacing = 6.5\nshare = 0.8\nclump = 0.3\nwhere = {{ slope = [0, 36], away = {{ road = \
         3, path = 2, water = 2 }} }}\nscale = [0.7, 1.4]\nsink = 0.1\nalign = 0.05\ncollide = 0.35\nfar = 1800\n"
    );
    let rocks = every(models, &["boulder", "rock"]);
    if !rocks.is_empty() {
        s += &format!(
            "\n[[plant]]\nname = \"rock\"\nmodels = {rocks:?}\nspacing = 22\nshare = 0.4\nclump = 0.7\nwhere = {{ away = {{ \
             road = 2, path = 1 }} }}\nshy = {{ tree = 1.5 }}\nscale = [0.5, 1.6]\nsink = 0.25\nalign = 0.7\nmesh = true\nwind \
             = false\nfar = 500\n"
        );
    }
    Some(s)
}
/// Eine Wiese aus den Grasmodellen des Spiels. Wie dicht, sagt ihre Größe: Flecken von einem Meter liegen einzeln
fn meadow(a: &Assets, models: &[String]) -> Option<String> {
    let grass = every(models, &["meadow", "grass"]);
    let info = a.cook.mesh_info(grass.first()?).ok()?;
    let wide = info.max - info.min;
    let many = (2.6 / (wide.x * wide.z).max(0.01)).clamp(0.7, 12.0);
    Some(format!(
        "# Written by `skald land sketch` with the models of this game. All keys: skald docs biomes\n[[grass]]\nmodels = \
         {grass:?}\nper_m2 = {many:.1}\nground = [\"meadow\"]\nscale = [0.7, 1.3]\npatches = [22, 0.8]        # patches of \
         22 m on 80 % of the ground\n"
    ))
}
/// Was der Aufruf verlangt
pub(super) struct Wish<'a> {
    pub name: &'a str,
    pub words: &'a str,
    pub size: f32,
    pub seed: u32,
    /// Ein Land dieses Namens ersetzen
    pub replace: bool,
    /// Auch eine Szene schreiben
    pub scene: bool,
}
pub(super) fn sketch(a: &Assets, w: &Wish) -> Result<Value> {
    let name = w.name;
    ensure!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)),
        "'{name}': only letters, digits, _ and - in the name of a land"
    );
    let f = a.game.join("lands").join(format!("{name}.toml"));
    ensure!(w.replace || !f.exists(), "lands/{name}.toml exists already. Take another --land, or --replace it");
    let sets: Vec<String> =
        a.list("textures", "png").iter().filter_map(|n| n.strip_suffix("_base").map(Into::into)).collect();
    let mut notes = vec![];
    let mut set = |role: &str, words: &[&str]| {
        find(&sets, words).cloned().unwrap_or_else(|| {
            notes.push(format!(
                "this game has no textures for {role}, so it has a plain colour. Put a set into textures/ or make one with \
                 `skald material new`, then write its name into [[ground]]"
            ));
            String::new()
        })
    };
    let ground = [
        set("grass", &["grass", "meadow", "moss", "forest"]),
        set("earth", &["earth", "dirt", "soil", "mud", "gravel", "sand"]),
        set("rock", &["rock", "cliff", "stone", "granite"]),
    ];
    let forest = a.game.join("biomes/forest.toml");
    let models = a.list("models", "skraw");
    let wood = if forest.exists() { None } else { wood(&models) };
    let lawn = a.game.join("biomes/meadow.toml");
    let grass = if lawn.exists() { None } else { meadow(a, &models) };
    let stock = Stock { ground, forest: forest.exists() || wood.is_some(), meadow: lawn.exists() || grass.is_some() };
    let s = write(w.words, w.size, w.seed, &stock)?;
    notes.splice(0..0, s.notes.iter().cloned());
    let mut saved = vec![];
    let mut save = |f: &Path, text: &str| -> Result<()> {
        std::fs::create_dir_all(f.parent().context("a file needs a folder")?)?;
        std::fs::write(f, text).with_context(|| f.display().to_string())?;
        saved.push(f.to_string_lossy().replace('\\', "/"));
        Ok(())
    };
    save(&f, &s.text)?;
    if let Some(t) = wood.filter(|_| s.forest) {
        save(&forest, &t)?;
    }
    if let Some(t) = grass.filter(|_| s.text.contains("file = \"meadow\"")) {
        save(&lawn, &t)?;
    }
    let scene = a.game.join("scenes").join(format!("{name}.toml"));
    if w.scene && scene.exists() {
        notes.push(format!("scenes/{name}.toml exists already and stays as it is"));
    } else if w.scene {
        let c = a.land(name)?;
        let new = start(a, name, &c.land, &s);
        save(&scene, &new.scene)?;
        let script = a.game.join("scripts").join(format!("{name}.luau"));
        if !script.exists() {
            save(&script, &new.script)?;
        }
        notes.extend(new.notes);
    } else if s.snow {
        notes.push("snow is weather and not ground: write snow_depth = 0.15 into [weather] of the scene".into());
    }
    let next = if w.scene {
        format!(
            "skald play --scene {name}, or skald dev --scene {name} to go on building. With start = \"{name}\" in game.toml \
             the game begins there"
        )
    } else {
        format!(
            "skald land map {name}, then land = \"{name}\" above the first table of a scene that has no terrain of its own. \
             The same command with --scene --replace also writes a scene to walk in"
        )
    };
    Ok(json!({"saved": saved, "notes": notes, "next": next}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_wood_of_what_the_game_has() {
        let m = ["bridge", "rock0", "tree0", "tree1"].map(String::from);
        let b = skald_land::desc::BiomeDesc::parse(&wood(&m).unwrap()).unwrap();
        assert_eq!((b.plant.len(), b.plant[0].models.len()), (2, 2));
        assert!(wood(&m[..2]).is_none());
        assert_eq!(find(&m, &["cliff", "rock"]).unwrap(), "rock0");
    }
}

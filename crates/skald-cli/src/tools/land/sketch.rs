//! `skald land sketch`: der Satz wird zur Datei, die Böden und der Wald kommen aus dem, was das Spiel schon hat.
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::assets::Assets;
use skald_land::tools::sketch::{Stock, sketch as write};

/// Der erste Name, in dem eines der Wörter steht. Die Wörter sind nach Eignung geordnet
fn find<'a>(all: &'a [String], words: &[&str]) -> Option<&'a String> {
    words.iter().find_map(|w| all.iter().find(|n| *n == w).or_else(|| all.iter().find(|n| n.contains(w))))
}
fn every(all: &[String], words: &[&str]) -> Vec<String> {
    all.iter().filter(|n| words.iter().any(|w| n.contains(w))).take(4).cloned().collect()
}
/// Ein Wald aus den Modellen des Spiels. `None`: Es hat keine Bäume
fn wood(models: &[String]) -> Option<String> {
    let trees = every(models, &["tree", "pine", "fir", "spruce", "oak", "birch", "beech"]);
    if trees.is_empty() {
        return None;
    }
    let mut s = format!(
        "# Written by `skald land sketch` with the models of this game. See \"Biomes\" in docs/en/land.md\n[[plant]]\nname = \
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
pub(super) fn sketch(a: &Assets, name: &str, words: &str, size: f32, seed: u32, replace: bool) -> Result<Value> {
    ensure!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)),
        "'{name}': only letters, digits, _ and - in the name of a land"
    );
    let f = a.game.join("lands").join(format!("{name}.toml"));
    ensure!(replace || !f.exists(), "lands/{name}.toml exists already. Take another --land, or --replace it");
    let sets: Vec<String> =
        a.list("textures", "png").iter().filter_map(|n| n.strip_suffix("_base").map(Into::into)).collect();
    let mut notes = vec![];
    let mut set = |role: &str, words: &[&str]| {
        find(&sets, words).cloned().unwrap_or_else(|| {
            notes.push(format!(
                "this game has no textures for {role}. Put a set into textures/ or make one with `skald material new`, \
                 then write its name into [[ground]]"
            ));
            words[0].into()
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
    let s = write(words, size, seed, &Stock { ground, forest: forest.exists() || wood.is_some() })?;
    notes.splice(0..0, s.notes);
    let mut saved = vec![f.to_string_lossy().replace('\\', "/")];
    std::fs::create_dir_all(f.parent().context("lands")?)?;
    std::fs::write(&f, &s.text)?;
    if let Some(w) = wood.filter(|_| s.forest) {
        std::fs::create_dir_all(forest.parent().context("biomes")?)?;
        std::fs::write(&forest, w)?;
        saved.push(forest.to_string_lossy().replace('\\', "/"));
    }
    Ok(json!({
        "saved": saved,
        "notes": notes,
        "next": format!("skald land map --land {name}, then land = \"{name}\" in a scene without a terrain of its own"),
    }))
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

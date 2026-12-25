use skald_core::assets::Assets;
use skald_edit::{LONG, Project};

pub fn long_files(a: &Assets, game: &str) -> Vec<String> {
    let mut p = Project::new(&a.game);
    let mut v = vec![];
    for s in a.list("scenes", "toml") {
        if p.open_scene(&s).is_err() {
            continue;
        }
        for f in p.scene_files(&s) {
            let (lines, _) = p.length(&f);
            if lines > LONG {
                v.push(format!(
                    "Hint: {f} has {lines} lines. 'skald --game {game} scene split --scene {s}' divides it"
                ));
            }
        }
    }
    v
}

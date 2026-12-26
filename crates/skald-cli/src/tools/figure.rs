use super::material::known;
use crate::form;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use skald_edit::write;
use skald_start::figure::{self, SURFACES};
use std::path::Path;

pub const NAME: &str = "figure";
pub const ABOUT: &str = "Figure of wood in a red cape that walks and runs, played with keys, mouse or gamepad";

const NO_KEYS: &str = "only = []";
const KEYS: &str = "only = [\"jump\", \"sprint\", \"use\"]";

fn switch_keys_on(dir: &Path) -> Result<bool> {
    let file = dir.join("input.toml");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let off = text.lines().any(|line| line.trim_end() == NO_KEYS);
    if off {
        write(&file, &text.replacen(NO_KEYS, KEYS, 1))?;
    }
    Ok(off)
}
pub fn create(dir: &Path, name: &str) -> Result<Value> {
    let files = [
        format!("models/{name}.skraw"),
        format!("characters/{name}.toml"),
        format!("anims/{name}.toml"),
        format!("prefabs/{name}.toml"),
    ];
    for file in &files {
        ensure!(!dir.join(file).exists(), "{file} exists already, choose another name for the figure");
    }
    let [model, character, anims, prefab] = files.map(|file| dir.join(file));
    figure::textures(&dir.join("textures"))?;
    let (mut new, mut kept) = (vec![], vec![]);
    for (surface, text) in SURFACES {
        let file = dir.join("materials").join(format!("{surface}.toml"));
        if known(dir, surface)?.is_some() {
            kept.push(surface);
            continue;
        }
        ensure!(
            !file.exists(),
            "{} exists but holds no material '{surface}'. Add one there, or rename the file",
            file.display()
        );
        write(&file, &format!("[{surface}]\n{text}"))?;
        new.push(surface);
    }
    figure::mesh()?.save(&model)?;
    write(&character, &figure::character(name))?;
    write(&anims, &figure::anims())?;
    let objects = form::of_objects(dir);
    let (word, text) = match objects {
        true => ("object", format!("[root]\ncharacter = \"{name}\"\nplayer = \"third\"\n")),
        false => (
            "prefab",
            format!("[[entity]]\nname = \"{name}\"\ncharacter = \"{name}\"\ncomponents.player = \"third\"\n"),
        ),
    };
    write(&prefab, &text)?;
    let keys = match switch_keys_on(dir)? {
        true => "jump, sprint and use are switched on in input.toml",
        false => "as they were",
    };
    Ok(json!({
        "model": name, "like": NAME, "about": ABOUT, "metres": [0.7, 1.8, 0.5],
        "character": character, "anims": anims, "prefab": prefab,
        "materials_written": new, "materials_kept": kept, "keys": keys,
        "next": format!("[[{word}]] with name = \"hero\", prefab = \"{name}\" and pos = [0, 0, 0] puts it into a scene"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_brings_everything_it_needs_and_replaces_nothing() {
        let dir = std::env::temp_dir().join(format!("skald_figure_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        write(&dir.join("game.toml"), "format = 2\n").unwrap();
        write(&dir.join("input.toml"), "# Keys\nonly = []\n").unwrap();
        write(&dir.join("materials.toml"), "[wood]\na = { set = \"oak\" }\n").unwrap();
        let made = create(&dir, "hero").unwrap();
        assert_eq!(made["materials_kept"], json!(["wood"]));
        assert_eq!(made["materials_written"], json!(["joint", "cloak"]));
        let text = |file: &str| std::fs::read_to_string(dir.join(file)).unwrap();
        assert_eq!(text("prefabs/hero.toml"), "[root]\ncharacter = \"hero\"\nplayer = \"third\"\n");
        assert_eq!(text("input.toml"), "# Keys\nonly = [\"jump\", \"sprint\", \"use\"]\n");
        assert!(text("characters/hero.toml").contains("model = \"hero\""));
        for file in ["models/hero.skraw", "textures/cloth_base.png", "textures/wood_base.png"] {
            assert!(dir.join(file).exists(), "{file}");
        }
        let twice = create(&dir, "hero").unwrap_err().to_string();
        assert!(twice.contains("models/hero.skraw exists already"), "{twice}");
        assert_eq!(create(&dir, "guard").unwrap()["materials_written"], json!([]));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

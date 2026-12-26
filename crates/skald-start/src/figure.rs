use crate::{FIGURE, models, textures};
use anyhow::{Context, Result};
use skald_asset::RawMesh;
use std::path::Path;

const MODEL: &str = "wanderer";
const SETS: [&str; 2] = ["wood", "cloth"];
pub const SURFACES: [(&str, &str); 3] = [
    ("wood", "grain = true\na = { set = \"wood\", size = 0.35 }\n"),
    ("joint", "grain = true\na = { set = \"wood\", size = 0.25, tint = [0.32, 0.26, 0.22], rough = 0.8 }\n"),
    (
        "cloak",
        "a = { set = \"cloth\", size = 0.16, tint = [0.42, 0.05, 0.035] }\n\
         cloth = true\ntwo_sided = true\nfolds = 0.3\n",
    ),
];

pub fn mesh() -> Result<RawMesh> {
    Ok(models::find(MODEL).with_context(|| format!("there is no model '{MODEL}'"))?())
}
pub fn textures(dir: &Path) -> Result<()> {
    let new: Vec<&str> = SETS.into_iter().filter(|set| !dir.join(format!("{set}_base.png")).exists()).collect();
    textures::write(dir, &new)
}
pub fn character(name: &str) -> String {
    let text = FIGURE[0].replace("\r\n", "\n").replace("\"wanderer\"", &format!("\"{name}\""));
    text.replace("anims/wanderer", &format!("anims/{name}"))
}
pub fn anims() -> String {
    FIGURE[1].replace("\r\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_surfaces_are_those_of_the_starter_game() {
        let whole: toml::Table = include_str!("../games/thirdperson/materials.toml").parse().unwrap();
        for (name, text) in SURFACES {
            assert_eq!(whole[name].as_table(), Some(&text.parse::<toml::Table>().unwrap()), "{name}");
        }
        let used = mesh().unwrap().materials;
        assert!(used.iter().all(|m| SURFACES.iter().any(|s| s.0 == m)), "{used:?}");
    }
    #[test]
    fn a_character_of_another_name_names_its_own_files() {
        let text = character("hero");
        let t: toml::Table = text.parse().unwrap();
        assert_eq!((t["model"].as_str(), t["anims"].as_str()), (Some("hero"), Some("hero")));
        assert!(!text.contains("wanderer") && anims().parse::<toml::Table>().unwrap().contains_key("stand"));
    }
}

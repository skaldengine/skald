mod act;
mod fresh;
mod kinds;
mod left;
mod uses;
mod worn;

pub use fresh::scene_texts;
pub(super) use uses::{Form, means, part, replaced};
pub use uses::{Use, Uses};

use anyhow::{Result, ensure};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Named {
    Scene,
    Script,
    Material,
    Prefab,
}
impl Named {
    pub fn title(self) -> &'static str {
        match self {
            Self::Scene => "scene",
            Self::Script => "script",
            Self::Material => "material",
            Self::Prefab => "prefab",
        }
    }
    pub fn file(self, name: &str) -> Option<String> {
        match self {
            Self::Scene => Some(format!("scenes/{name}.toml")),
            Self::Script => Some(format!("scripts/{name}.luau")),
            Self::Material => None,
            Self::Prefab => Some(format!("prefabs/{name}.toml")),
        }
    }
    pub fn of_file(file: &str) -> Option<(Self, &str)> {
        let part = |dir: &str, end: &str| file.strip_prefix(dir)?.strip_suffix(end);
        let scene = part("scenes/", ".toml").filter(|n| !n.contains('/')).map(|n| (Self::Scene, n));
        scene
            .or_else(|| Some((Self::Script, part("scripts/", ".luau")?)))
            .or_else(|| Some((Self::Prefab, part("prefabs/", ".toml")?)))
    }
    pub fn check(self, name: &str) -> Result<()> {
        let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        let any = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
        match self {
            Self::Scene => ensure!(
                !name.is_empty() && name.chars().all(small),
                "A scene name has only small letters, digits and _, it is also its file name"
            ),
            Self::Material => ensure!(
                !name.is_empty() && name.chars().all(any),
                "The name of a material has only letters, digits, _ and -"
            ),
            Self::Script | Self::Prefab => ensure!(
                name.split('/').all(|p| !p.is_empty() && p.chars().all(any)),
                "The name of a {} has only letters, digits, _ and -, and / between folders",
                self.title()
            ),
        }
        Ok(())
    }
}
pub(super) fn script_of(scene: &str) -> String {
    format!("scripts/{scene}.luau")
}

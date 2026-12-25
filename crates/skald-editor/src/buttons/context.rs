use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Context {
    #[default]
    Global,
    Scene,
    Hierarchy,
    Files,
    Scripts,
    Sequence,
    Menus,
    Game,
}
impl Context {
    pub const ALL: [Self; 8] = [
        Self::Global,
        Self::Scene,
        Self::Hierarchy,
        Self::Files,
        Self::Scripts,
        Self::Sequence,
        Self::Menus,
        Self::Game,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Scene => "scene",
            Self::Hierarchy => "hierarchy",
            Self::Files => "files",
            Self::Scripts => "scripts",
            Self::Sequence => "sequence",
            Self::Menus => "menus",
            Self::Game => "game",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Global => "Everywhere",
            Self::Scene => "Scene",
            Self::Hierarchy => "Hierarchy",
            Self::Files => "Files",
            Self::Scripts => "Scripts",
            Self::Sequence => "Sequence",
            Self::Menus => "Menus",
            Self::Game => "Game",
        }
    }
    pub fn of(panel: &str) -> Self {
        match panel {
            "viewport" => Self::Scene,
            "outline" => Self::Hierarchy,
            "library" | "data" => Self::Files,
            "scripts" | "shaders" => Self::Scripts,
            "sequence" | "clips" => Self::Sequence,
            "screens" => Self::Menus,
            "game" => Self::Game,
            _ => Self::Global,
        }
    }
    pub fn order(self) -> impl Iterator<Item = Self> {
        [Some(self), Some(Self::Global).filter(|g| *g != self)].into_iter().flatten()
    }
}

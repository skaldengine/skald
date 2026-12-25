use crate::theme::icons;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum AssetKind {
    Model,
    Prefab,
    Character,
    Material,
    Texture,
    Sound,
    Sky,
    Effect,
    Sprite,
}
impl AssetKind {
    pub const ALL: [Self; 9] = [
        Self::Model,
        Self::Sprite,
        Self::Prefab,
        Self::Character,
        Self::Material,
        Self::Texture,
        Self::Effect,
        Self::Sound,
        Self::Sky,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::Model => "Models",
            Self::Prefab => "Prefabs",
            Self::Character => "Characters",
            Self::Material => "Materials",
            Self::Texture => "Textures",
            Self::Sound => "Sounds",
            Self::Sky => "Skies",
            Self::Effect => "Effects",
            Self::Sprite => "Sprites",
        }
    }
    pub fn stands(self) -> bool {
        matches!(self, Self::Model | Self::Prefab | Self::Character | Self::Effect | Self::Sprite)
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Model => icons::CUBE,
            Self::Prefab => icons::PACKAGE,
            Self::Character => icons::PERSON_SIMPLE_RUN,
            Self::Material => icons::PAINT_BUCKET,
            Self::Texture => icons::CHECKERBOARD,
            Self::Sound => icons::SPEAKER_HIGH,
            Self::Sky => icons::CLOUD_SUN,
            Self::Effect => icons::SPARKLE,
            Self::Sprite => icons::PERSON_ARMS_SPREAD,
        }
    }
}
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Asset {
    pub kind: AssetKind,
    pub name: String,
}

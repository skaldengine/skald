//! Herkunft: aus welcher Zeile welcher Datei ein Ding der Welt stammt. So findet ein Klick ins Bild den Text.
use std::{fmt, sync::Arc};

/// Arten von Dingen, die in Szenen und Prefabs aufgezählt werden
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum ThingKind {
    Object,
    Entity,
    Place,
    Prefab,
    Scatter,
    Light,
    Decal,
    Water,
    Mist,
    Zone,
    Indoor,
    Joint,
    Rope,
    Cloth,
    Volume,
    Vehicle,
}
impl ThingKind {
    pub const ALL: [Self; 16] = [
        Self::Object,
        Self::Entity,
        Self::Prefab,
        Self::Place,
        Self::Scatter,
        Self::Light,
        Self::Decal,
        Self::Water,
        Self::Mist,
        Self::Zone,
        Self::Indoor,
        Self::Joint,
        Self::Rope,
        Self::Cloth,
        Self::Volume,
        Self::Vehicle,
    ];
    /// Name der Tabelle: `[[entity]]`
    pub const fn key(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Entity => "entity",
            Self::Place => "place",
            Self::Prefab => "prefab",
            Self::Scatter => "scatter",
            Self::Light => "light",
            Self::Decal => "decal",
            Self::Water => "water",
            Self::Mist => "mist",
            Self::Zone => "zone",
            Self::Indoor => "indoor",
            Self::Joint => "joint",
            Self::Rope => "rope",
            Self::Cloth => "cloth",
            Self::Volume => "volume",
            Self::Vehicle => "vehicle",
        }
    }
    pub fn from_key(k: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|x| x.key() == k)
    }
}

/// Woher ein Ding kommt
#[derive(Clone, PartialEq, Debug)]
pub struct Origin {
    /// Datei im Ordner des Spiels, mit `/`: `scenes/valley/rocks.toml`
    pub file: Arc<str>,
    pub kind: ThingKind,
    /// Das wievielte seiner Art in dieser Datei, ab 0
    pub nr: u32,
    /// Zeile, in der `[[…]]` steht, ab 1
    pub line: u32,
    /// Steht in einem Prefab: der `[[prefab]]`, der es hingestellt hat
    pub within: Option<Arc<Origin>>,
}
impl Origin {
    /// Das Ding in der Szenendatei selbst: bei Teilen von Prefabs der äußerste `[[prefab]]`
    pub fn root(&self) -> &Origin {
        self.within.as_deref().map_or(self, |o| o.root())
    }
    /// Dieselbe Herkunft, hingestellt von `outer`
    pub(super) fn inside(&self, outer: &Arc<Origin>) -> Self {
        let within = match &self.within {
            Some(w) => Arc::new(w.inside(outer)),
            None => outer.clone(),
        };
        Self { within: Some(within), ..self.clone() }
    }
}
impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

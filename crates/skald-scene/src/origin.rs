use std::{fmt, sync::Arc};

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

#[derive(Clone, PartialEq, Debug)]
pub struct Origin {
    pub file: Arc<str>,
    pub kind: ThingKind,
    pub nr: u32,
    pub line: u32,
    pub within: Option<Arc<Origin>>,
}
impl Origin {
    pub fn root(&self) -> &Origin {
        self.within.as_deref().map_or(self, |o| o.root())
    }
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

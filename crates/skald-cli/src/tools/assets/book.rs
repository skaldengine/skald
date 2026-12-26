use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use skald_fetch::free::{Asset, Kind, LICENCE, NAME, Offer};
use std::{collections::BTreeMap, fs, path::Path};

pub const FILE: &str = "assets.toml";
const HEAD: &str = "# Written by `skald assets add`: what was taken from elsewhere, who made it and under which \
                    licence.\n\n";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub by: Vec<String>,
    pub source: String,
    pub page: String,
    pub licence: String,
    pub size: String,
    pub bytes: u64,
    pub checksum: String,
}
impl Entry {
    pub fn new(asset: &Asset, offer: &Offer) -> Self {
        Self {
            id: asset.id.clone(),
            title: asset.title.clone(),
            by: asset.by.clone(),
            source: NAME.into(),
            page: asset.page(),
            licence: LICENCE.into(),
            size: offer.size.clone(),
            bytes: offer.bytes(),
            checksum: asset.mark.clone(),
        }
    }
}

type All = BTreeMap<String, Entry>;

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    #[serde(skip_serializing_if = "All::is_empty")]
    pub model: All,
    #[serde(skip_serializing_if = "All::is_empty")]
    pub surface: All,
    #[serde(skip_serializing_if = "All::is_empty")]
    pub sky: All,
}
impl Book {
    pub fn read(game: &Path) -> Result<Self> {
        let file = game.join(FILE);
        if !file.exists() {
            return Ok(Self::default());
        }
        toml::from_str(&fs::read_to_string(&file)?).with_context(|| format!("{FILE} has an error, fix that first"))
    }
    pub fn write(&self, game: &Path) -> Result<()> {
        skald_edit::write(&game.join(FILE), &format!("{HEAD}{}", toml::to_string(self)?))
    }
    pub fn of(&self, kind: Kind) -> &All {
        match kind {
            Kind::Model => &self.model,
            Kind::Surface => &self.surface,
            Kind::Sky => &self.sky,
        }
    }
    pub fn note(&mut self, kind: Kind, name: &str, entry: Entry) {
        let all = match kind {
            Kind::Model => &mut self.model,
            Kind::Surface => &mut self.surface,
            Kind::Sky => &mut self.sky,
        };
        all.insert(name.into(), entry);
    }
}

mod files;
mod list;
mod load;

pub use files::{Offer, Piece};
pub use list::Catalog;
pub use load::Scratch;

use crate::{net::Net, watch::Watch};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const NAME: &str = "Poly Haven";
pub const LICENCE: &str = "CC0 1.0";
pub const SITE: &str = "https://polyhaven.com";
pub const SIZES: [&str; 3] = ["1k", "2k", "4k"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Model,
    Surface,
    Sky,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Surface => "surface",
            Self::Sky => "sky",
        }
    }
}

pub fn home() -> Option<PathBuf> {
    Some(skald_packages::shared()?.with_file_name("assets"))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub id: String,
    pub title: String,
    pub kind: Kind,
    pub about: String,
    pub by: Vec<String>,
    pub tags: Vec<String>,
    pub loads: u64,
    pub triangles: u64,
    pub metres: Vec<f32>,
    pub mark: String,
    pub picture: String,
}

impl Asset {
    pub fn page(&self) -> String {
        format!("{SITE}/a/{}", self.id)
    }
}

pub struct Haven<'a> {
    pub net: Option<&'a Net>,
    pub at: PathBuf,
    pub watch: Watch<'a>,
    api: String,
    hosts: Vec<String>,
}

impl<'a> Haven<'a> {
    pub fn new(net: Option<&'a Net>, at: PathBuf, watch: Watch<'a>) -> Self {
        let hosts = ["api.polyhaven.com", "cdn.polyhaven.com", "dl.polyhaven.org"];
        Self { net, at, watch, api: "https://api.polyhaven.com".into(), hosts: hosts.map(String::from).into() }
    }
    #[cfg(test)]
    pub(crate) fn there(net: Option<&'a Net>, at: PathBuf, watch: Watch<'a>, api: &str) -> Self {
        Self { net, at, watch, api: api.into(), hosts: vec!["127.0.0.1".into()] }
    }
    fn knows(&self, url: &str) -> bool {
        crate::login::Host::of(url).is_some_and(|host| self.hosts.iter().any(|h| h == host.name()))
    }
}

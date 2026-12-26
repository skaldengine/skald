use super::{Asset, Haven, Kind};
use crate::{
    disk,
    fail::{Code, Fail, Result, clean},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

const FRESH: u64 = 12 * 3600;
const LONGEST: usize = 80;
const LONG: usize = 4;

#[derive(Debug)]
pub struct Catalog {
    pub assets: Vec<Asset>,
    pub old: Option<Fail>,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    read: u64,
    etag: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Raw {
    r#type: u8,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    authors: BTreeMap<String, Value>,
    #[serde(default)]
    download_count: u64,
    #[serde(default)]
    polycount: Option<f64>,
    #[serde(default)]
    dimensions: Vec<f64>,
    #[serde(default)]
    files_hash: String,
    thumbnail_url: String,
    #[serde(default)]
    nsfw: bool,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn is_id(id: &str) -> bool {
    (1..LONGEST).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}

impl Haven<'_> {
    pub fn all(&self) -> Result<Catalog> {
        let file = self.at.join("polyhaven.json");
        let saved: Option<Saved> = fs::read(&file).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let now = now();
        let saved = match saved {
            Some(s) if (s.read..s.read + FRESH).contains(&now) => return Ok(Catalog { assets: s.assets, old: None }),
            saved => saved,
        };
        let etag = saved.as_ref().and_then(|s| s.etag.as_deref());
        match (self.fetch(etag), saved) {
            (Ok(Some((assets, etag))), _) => self.keep(Saved { read: now, etag, assets }),
            (Ok(None), Some(saved)) => self.keep(Saved { read: now, ..saved }),
            (Ok(None), None) => Err(Fail::new(Code::Answer, format!("{} gives an empty answer", self.api))),
            (Err(e), Some(saved)) => Ok(Catalog { assets: saved.assets, old: Some(e) }),
            (Err(e), None) => Err(e),
        }
    }
    fn keep(&self, saved: Saved) -> Result<Catalog> {
        if let Ok(bytes) = serde_json::to_vec(&saved) {
            disk::write_whole(&self.at.join("polyhaven.json"), &bytes).ok();
        }
        Ok(Catalog { assets: saved.assets, old: None })
    }
    fn fetch(&self, etag: Option<&str>) -> Result<Option<(Vec<Asset>, Option<String>)>> {
        let page = self.online()?.page(&format!("{}/assets", self.api), None, etag)?;
        if page.status == 304 {
            return Ok(None);
        }
        let bad = |e: serde_json::Error| {
            Fail::new(Code::Answer, format!("{} gives a list that cannot be read: {}", self.api, clean(e)))
        };
        let all: BTreeMap<String, Value> = serde_json::from_slice(&page.bytes).map_err(bad)?;
        let mut assets: Vec<Asset> = all.into_iter().filter_map(|(id, value)| self.asset(id, value)).collect();
        if assets.is_empty() {
            return Err(Fail::new(Code::Answer, format!("{} gives a list without anything in it", self.api)));
        }
        assets.sort_by_key(|a| std::cmp::Reverse(a.loads));
        Ok(Some((assets, page.etag)))
    }
    fn asset(&self, id: String, value: Value) -> Option<Asset> {
        let raw = Raw::deserialize(value).ok()?;
        let kind = [Kind::Sky, Kind::Surface, Kind::Model].into_iter().nth(raw.r#type.into())?;
        if !is_id(&id) || raw.nsfw || !self.knows(&raw.thumbnail_url) {
            return None;
        }
        let mut tags: Vec<String> = raw.categories.iter().chain(&raw.tags).map(|t| clean(t).to_lowercase()).collect();
        tags.sort();
        tags.dedup();
        Some(Asset {
            title: clean(raw.name),
            kind,
            about: clean(raw.description),
            by: raw.authors.keys().map(clean).collect(),
            tags,
            loads: raw.download_count,
            triangles: raw.polycount.unwrap_or_default().max(0.0) as u64,
            metres: raw.dimensions.iter().map(|d| (*d / 1000.0) as f32).collect(),
            mark: clean(raw.files_hash),
            picture: raw.thumbnail_url,
            id,
        })
    }
}

impl Catalog {
    pub fn find(&self, id: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.id.eq_ignore_ascii_case(id))
    }
    pub fn search(&self, words: &str, kind: Option<Kind>) -> Vec<&Asset> {
        let words: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
        let mut hits: Vec<(u32, &Asset)> = self
            .assets
            .iter()
            .filter(|a| kind.is_none_or(|k| k == a.kind))
            .filter_map(|a| Some((words.iter().map(|w| weight(a, w)).sum::<Option<u32>>()?, a)))
            .collect();
        hits.sort_by_key(|(weight, a)| std::cmp::Reverse((*weight, a.loads)));
        hits.into_iter().map(|(_, a)| a).collect()
    }
}

fn weight(a: &Asset, word: &str) -> Option<u32> {
    let title = a.title.to_lowercase();
    let any = |text: &str, fits: &dyn Fn(&str) -> bool| text.split(|c: char| !c.is_alphanumeric()).any(fits);
    let whole = |text: &str| any(text, &|w| w == word);
    let part = |text: &str| any(text, &|w| w.starts_with(word)) || word.len() >= LONG && text.contains(word);
    match () {
        () if whole(&title) => Some(4),
        () if a.tags.iter().any(|t| whole(t)) => Some(3),
        () if part(&title) || part(&a.id.to_lowercase()) => Some(2),
        () if a.tags.iter().any(|t| part(t)) || part(&a.about.to_lowercase()) => Some(1),
        () => None,
    }
}

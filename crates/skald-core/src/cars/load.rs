//! `surfaces.toml` und `tracks/<name>.toml` lesen, Ideallinien je Breite eines Autos.
use crate::assets::Assets;
use anyhow::{Context, Result};
use skald_drive::{
    Surfaces,
    track::{Line, Road, TrackDesc, line},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

pub struct Track {
    pub name: String,
    pub road: Road,
    lines: Mutex<BTreeMap<u32, Arc<Line>>>,
}
impl Track {
    pub fn new(name: &str, road: Road) -> Self {
        Self { name: name.into(), road, lines: Default::default() }
    }
    /// Ideallinie für ein Auto dieser Breite
    pub fn line(&self, width: f32) -> Arc<Line> {
        let key = (width * 5.0).round() as u32;
        // Nicht unter dem Schloss rechnen
        if let Some(l) = self.lines.lock().unwrap().get(&key) {
            return l.clone();
        }
        let l = Arc::new(line::best(&self.road, key as f32 * 0.1 + 0.35));
        self.lines.lock().unwrap().insert(key, l.clone());
        l
    }
}
impl Assets {
    pub fn surfaces_of_cars(&self) -> Result<Surfaces> {
        Surfaces::parse(&if self.has("surfaces.toml") { self.text("surfaces.toml")? } else { String::new() })
    }
    pub fn track_desc(&self, name: &str) -> Result<TrackDesc> {
        let file = format!("tracks/{name}.toml");
        TrackDesc::parse(
            &self.text(&file).with_context(|| {
                format!("track '{name}' does not exist. Available: {:?}", self.list("tracks", "toml"))
            })?,
        )
        .with_context(|| file)
    }
    pub fn track(&self, name: &str) -> Result<Track> {
        let (d, all) = (self.track_desc(name)?, self.surfaces_of_cars()?);
        let (road, _) = self.cook.road(&d, &all).with_context(|| format!("tracks/{name}.toml"))?;
        Ok(Track::new(name, road))
    }
}

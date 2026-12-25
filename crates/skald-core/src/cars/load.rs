//! `surfaces.toml` und `tracks/<name>.toml` lesen, Ideallinien je Breite eines Autos.
use crate::{assets::Assets, tally};
use anyhow::{Context, Result, ensure};
use rapier3d::prelude::TriMesh;
use skald_drive::{
    Surfaces,
    track::{Line, Road, TrackDesc, line},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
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
struct Last {
    from: [String; 2],
    track: Arc<Track>,
    solid: Option<Arc<TriMesh>>,
}
#[derive(Clone, Default)]
pub struct LastTrack(Arc<Mutex<Option<Last>>>);
impl LastTrack {
    fn get(&self) -> MutexGuard<'_, Option<Last>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
impl Assets {
    fn surfaces_text(&self) -> Result<String> {
        if self.has("surfaces.toml") { self.text("surfaces.toml") } else { Ok(String::new()) }
    }
    pub fn surfaces_of_cars(&self) -> Result<Surfaces> {
        Surfaces::parse(&self.surfaces_text()?)
    }
    pub(super) fn solid_track(&self, track: &Arc<Track>, model: &str) -> Result<Arc<TriMesh>> {
        let solid = self.solid(model)?;
        if let Some(l) = self.last_track.get().as_mut().filter(|l| Arc::ptr_eq(&l.track, track)) {
            drop(l.solid.replace(solid.clone()));
        }
        Ok(solid)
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
    pub fn track(&self, name: &str) -> Result<Arc<Track>> {
        let (mut d, text) = (self.track_desc(name)?, self.surfaces_text()?);
        let all = Surfaces::parse(&text)?;
        if d.on_land() {
            self.follow_land(&mut d, &all).with_context(|| format!("tracks/{name}.toml"))?;
        }
        let from = [text, self.cook.track_ground_key(&d)];
        let same = |l: &&Last| l.track.name == name && l.from == from && l.track.road.desc == d;
        if let Some(l) = self.last_track.get().as_ref().filter(same) {
            return Ok(l.track.clone());
        }
        tally::add("track laid out", 1);
        let (road, _) = self.cook.road(&d, &all).with_context(|| format!("tracks/{name}.toml"))?;
        let track = Arc::new(Track::new(name, road));
        *self.last_track.get() = Some(Last { from, track: track.clone(), solid: None });
        Ok(track)
    }
    /// Den Verlauf einer Straße des Landes übernehmen: alle paar Meter ein Punkt mit Höhe, Breite und Neigung
    fn follow_land(&self, d: &mut TrackDesc, all: &Surfaces) -> Result<()> {
        /// Dichter wird es nicht genauer, und jeder Punkt kostet beim Laden
        const STEP: f32 = 6.0;
        let c = self.land(&d.land)?;
        let roads = || c.land.lines.iter().filter(|l| l.river.is_none());
        let l = roads().find(|l| l.name == d.spline).with_context(|| {
            let have: Vec<&str> = roads().map(|l| l.name.as_str()).collect();
            format!("lands/{}.toml has no [[spline]] '{}'. Available: {}", d.land, d.spline, have.join(", "))
        })?;
        let (way, len) = (&l.way, l.way.length());
        ensure!(len > 30.0, "the spline '{}' is only {len:.0} m long", d.spline);
        ensure!(l.widest > 1.0, "the spline '{}' has no width, so nothing can drive on it", d.spline);
        let n = (len / STEP).ceil() as usize;
        d.closed = way.closed();
        d.columns = "x z y width bank".into();
        let last = if d.closed { n } else { n + 1 };
        let row = |i: usize| {
            let p = way.at(i as f32 * len / n as f32);
            format!("{} {} {} {} {}\n", p.pos.x, p.pos.z, p.pos.y, p.width, p.bank)
        };
        d.points = (0..last).map(row).collect();
        // Fahrer rechnen mit dem Belag, der im Namen des Materials steht
        if d.surface == TrackDesc::default().surface
            && let Some(s) = l.desc.surface.split('_').find(|w| all.find(w).is_some())
        {
            d.surface = s.into();
        }
        Ok(())
    }
}

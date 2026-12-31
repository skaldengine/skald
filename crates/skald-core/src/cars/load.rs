use crate::{assets::Assets, tally};
use anyhow::{Context, Result, ensure};
use rapier3d::prelude::TriMesh;
use skald_drive::{
    Surfaces,
    track::{Line, Road, TrackDesc, line},
};
use skald_land::Paving;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError},
};

const BESIDE: f32 = 0.2;

pub struct Track {
    pub name: String,
    pub road: Road,
    lines: Mutex<BTreeMap<u32, Arc<Line>>>,
    paving: OnceLock<Arc<Paving>>,
}
impl Track {
    pub fn new(name: &str, road: Road) -> Self {
        Self { name: name.into(), road, lines: Default::default(), paving: Default::default() }
    }
    pub fn paving(&self) -> &Arc<Paving> {
        self.paving.get_or_init(|| {
            let mut all = Paving::default();
            self.road.slabs(BESIDE).for_each(|s| all.add(s));
            Arc::new(all)
        })
    }
    pub fn line(&self, width: f32) -> Arc<Line> {
        let key = (width * 5.0).round() as u32;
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
        self.switched_on("cars", &format!("The track '{name}'"))?;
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
    fn follow_land(&self, d: &mut TrackDesc, all: &Surfaces) -> Result<()> {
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
        if d.surface == TrackDesc::default().surface
            && let Some(s) = l.desc.surface.split('_').find(|w| all.find(w).is_some())
        {
            d.surface = s.into();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grass_keeps_away_from_a_track_like_everything_scattered() {
        let bends = "points = \"\"\"\n0 0\n120 -30\n190 40\n120 90\n60 60\n-40 100\n-90 30\n\"\"\"\n";
        let beside = "[[kerb]]\nfrom = \"auto\"\n[[patch]]\nfrom = 100\nto = 180\nside = \"left\"\nwidth = 12\n";
        let (mut on, mut off) = (0, 0);
        for closed in [true, false] {
            let text = format!("width = 9\nclosed = {closed}\ncolumns = \"x z\"\n{bends}{beside}");
            let road = Road::new(&TrackDesc::parse(&text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap();
            let t = Track::new("ring", road);
            for k in 0..20_000 {
                let (x, z) = ((k * 71 % 3301) as f32 * 0.1 - 110.0, (k * 113 % 2003) as f32 * 0.1 - 60.0);
                let (past, taken) = (t.road.outside(x, z), t.paving().taken(glam::Vec2::new(x, z)));
                assert!(taken || past > BESIDE - 0.19, "{x} {z} is free, {past} m beside the verge");
                assert!(!taken || past < BESIDE + 0.19, "{x} {z} is taken, {past} m beside the verge");
                (on, off) = (on + taken as usize, off + !taken as usize);
            }
            let c = t.road.list[0];
            let before = |m: f32| glam::Vec2::new(c.p.x, c.p.z) - c.t * m;
            let (near, far) = (before(0.1), before(41.0));
            assert!(t.paving().taken(near), "closed = {closed}");
            assert!(closed || t.road.outside(far.x, far.y) > 40.0, "{} m", t.road.outside(far.x, far.y));
        }
        assert!(on > 3000 && off > 10_000, "{on} {off}");
    }
}

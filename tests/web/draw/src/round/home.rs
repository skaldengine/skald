use anyhow::Result;
use serde_json::{Map, Value};
use skald_core::{
    assets::Assets,
    files::{self, personal::user_dir, user},
    settings::Saved,
    world::World,
};
use std::{io::ErrorKind, path::PathBuf};

const EVERY: f32 = 1.0;

pub struct Home {
    store: PathBuf,
    prefs: PathBuf,
    kept: Saved,
    since: f32,
}
impl Home {
    pub fn open(a: &mut Assets) -> (Self, Map<String, Value>) {
        let own = a.info.clone().own(a.name());
        let dir = user_dir(&own).unwrap_or_else(|| own.into());
        let [store, prefs, saves] = ["save.json", "settings.toml", "saves"].map(|n| dir.join(n));
        a.saves.open(&saves);
        a.desk.settings.read(&prefs).iter().for_each(|w| log::warn!("{w}"));
        let kept = a.desk.settings.saved.clone();
        let old = Self::read(&store);
        (Self { store, prefs, kept, since: 0.0 }, old)
    }
    fn read(p: &PathBuf) -> Map<String, Value> {
        let all = user::read(p).and_then(|b| Ok(serde_json::from_slice(&b)?));
        all.unwrap_or_else(|e| {
            if e.kind() != ErrorKind::NotFound {
                log::warn!("{} cannot be read and is put aside: {e}", p.display());
                user::rename(p, p.with_extension("damaged")).ok();
            }
            Map::new()
        })
    }
    pub fn tend(&mut self, a: &Assets, w: &mut World, dt: f32) -> Result<()> {
        self.since += dt;
        if self.since >= EVERY { self.keep(a, w) } else { Ok(()) }
    }
    pub fn keep(&mut self, a: &Assets, w: &mut World) -> Result<()> {
        self.since = 0.0;
        if w.store_dirty {
            files::save(&self.store, &serde_json::to_vec(&w.store)?)?;
            w.store_dirty = false;
        }
        if a.desk.settings.saved != self.kept {
            a.desk.settings.write(&self.prefs)?;
            self.kept = a.desk.settings.saved.clone();
        }
        Ok(())
    }
}

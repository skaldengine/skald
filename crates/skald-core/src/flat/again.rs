//! Für den Editor: Bilder nach einer Änderung an ihrer Beschreibung sofort neu zeigen, und eine Bewegung an einer
//! Stelle anhalten, um sie anzusehen.
use super::{Drawn, Sprite};
use crate::world::{Entity, World};
use anyhow::{Error, Result};
use std::{collections::BTreeSet, sync::Arc};

impl Sprite {
    /// Dasselbe Ding mit einer anderen Beschreibung des Bogens, bei dieser Sekunde dieser Bewegung. Gibt es sie nicht
    /// (mehr), steht es am Anfang seiner ersten
    fn renew(&mut self, d: Arc<Drawn>, clip: &str, at: f32) -> Result<()> {
        let marks = self.bones();
        d.keep_art(&self.drawn);
        let mut s = Self::new(&self.desc, d, self.layer)?;
        let sheet = &s.drawn.sheet;
        if let Some(c) = sheet.clip(clip) {
            s.play.play(c, true);
            s.play.seek(&sheet.clips, at);
        }
        if let (Some(rig), Some(p)) = (&mut s.rig, &sheet.puppet) {
            rig.set_marks(p, &sheet.clips, &marks);
        }
        (s.flash, s.fade, s.alpha, s.squash) = (self.flash, self.fade, self.alpha, self.squash);
        s.play.speed = self.play.speed;
        *self = s;
        Ok(())
    }
    /// Kommt sein Bild aus dieser Datei?
    fn is_from(&self, file: &str) -> bool {
        self.drawn.sheet.files.iter().any(|f| f == file)
            || file.strip_prefix("sprites/").and_then(|f| f.strip_suffix(".toml")) == Some(self.desc.image.as_str())
    }
}
impl World {
    /// Diese Dateien haben einen neuen Text. Was sich nicht lesen lässt, bleibt im Bild, wie es war
    pub fn redraw2(&mut self, files: &BTreeSet<String>) -> Result<()> {
        let Some(p) = &self.flat else { return Ok(()) };
        p.shelf.forget(files);
        let mut bad: Option<Error> = None;
        for s in self.entities.iter_mut().filter_map(|e| e.sprite.as_deref_mut()) {
            if !files.iter().any(|f| s.is_from(f)) {
                continue;
            }
            let (clip, at) = (s.clip().to_string(), s.play.time(&s.drawn.sheet.clips));
            if let Err(e) = p.shelf.get(&s.desc.image).and_then(|d| s.renew(d, &clip, at)) {
                bad.get_or_insert(e);
            }
        }
        bad.map_or(Ok(()), Err)
    }
    /// Steht etwas in der Szene, dessen Bild aus dieser Datei kommt?
    pub fn wears2(&self, file: &str) -> bool {
        self.flat.is_some() && self.entities.iter().any(|e: &Entity| e.sprite.as_ref().is_some_and(|s| s.is_from(file)))
    }
    /// Alles mit einem Bild aus dieser Datei bei dieser Sekunde der Bewegung zeigen, leer: wie am Anfang
    pub fn pose2(&mut self, file: &str, clip: &str, at: f32) {
        let all = self.entities.iter_mut().filter_map(|e| e.sprite.as_deref_mut());
        for s in all.filter(|s| s.is_from(file)) {
            let clip = if clip.is_empty() { s.desc.clip.clone() } else { clip.into() };
            // Dieselbe Beschreibung wie bisher, das ging schon einmal gut
            let _ = s.renew(s.drawn.clone(), &clip, at);
        }
    }
}

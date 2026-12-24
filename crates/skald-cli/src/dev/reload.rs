//! Geänderte Dateien abholen, Großes nebenher aufbereiten lassen, den Rest sofort einspielen.
use super::{
    Dev,
    cook::Cooked,
    files::{Art, Kind},
};
use crate::session::Session;
use anyhow::Result;
use skald_core::cars::model_of;
use std::{
    collections::BTreeSet,
    path::PathBuf,
    time::{Duration, Instant},
};

impl Dev {
    /// Warten, bis gespeicherte Dateien angekommen und verarbeitet sind.
    pub fn settle_files(&mut self, s: &mut Session, quiet: Duration) -> Result<()> {
        std::thread::sleep(quiet.min(Duration::from_millis(250)));
        let t = Instant::now();
        loop {
            self.reload(s)?;
            if self.files.is_idle() && self.kitchen.is_idle() || t.elapsed() > Duration::from_secs(180) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    pub(super) fn reload(&mut self, s: &mut Session) -> Result<()> {
        let Some(files) = self.files.settled() else { return Ok(()) };
        if self.light {
            // Auch was erst aufbereitet wird oder was gerade keine Szene braucht: Die Bibliothek zeigt es trotzdem
            self.changed.extend(files.iter().filter(|p| self.files.kind(p).is_some()).cloned());
        }
        let mut kinds: BTreeSet<Kind> = files.iter().filter_map(|p| self.files.kind(p)).collect();
        self.prepare(s, &mut kinds);
        let cooked = self.kitchen.take();
        if kinds.is_empty() && cooked.is_empty() {
            return Ok(());
        }
        let names = self.names(&files, &kinds, &cooked);
        self.apply(s, kinds, cooked, names)
    }
    /// Modelle und Texturen aus `kinds` nehmen und aufbereiten lassen.
    fn prepare(&mut self, s: &mut Session, kinds: &mut BTreeSet<Kind>) {
        for k in kinds.clone() {
            let Kind::Art(art) = &k else { continue };
            kinds.remove(&k);
            let used = match art {
                // Die Maße aller Modelle sind seit dem Start bekannt, auch die aus anderen Szenen
                Art::Model(n) => s.e.r.res.mesh_ids.contains_key(n) || s.e.a.models.contains_key(n),
                Art::Set(n) => s.e.r.res.sets.contains_key(n),
            };
            if used {
                s.note = Some((format!("Preparing {art} …"), Instant::now()));
                self.kitchen.start(art.clone(), s.e.a.cook.clone());
            } else if s.banner.is_some() || matches!(art, Art::Model(n) if Self::races_on(s, n)) {
                // Unbenutztes wird geladen, sobald eine Szene es braucht. Vielleicht hat sie genau darauf gewartet
                kinds.insert(Kind::World);
            }
        }
    }
    /// Ein Modell aus dem Text neu aufbereiten, den der Editor zeigt. `false`: Es ist noch anderes in Arbeit
    pub fn cook(&mut self, s: &Session, model: &str) -> bool {
        if !self.kitchen.is_idle() {
            return false;
        }
        self.kitchen.start(Art::Model(model.into()), s.e.a.cook.clone());
        true
    }
    /// Eine Strecke auf der Straße eines Landes hat kein Modell, ihre Datei gehört zur Welt
    fn races_on(s: &Session, model: &str) -> bool {
        s.e.game.world.borrow().scene.track.as_deref().is_some_and(|t| model_of(t) == model)
    }
    /// Namen für den Bericht: höchstens fünf, danach nur noch die Anzahl
    fn names(&self, files: &[PathBuf], kinds: &BTreeSet<Kind>, cooked: &[Cooked]) -> Vec<String> {
        let mut names: Vec<String> = files
            .iter()
            .filter(|p| self.files.kind(p).is_some_and(|k| kinds.contains(&k)))
            .map(|p| p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/"))
            .collect();
        names.extend(cooked.iter().map(|c| c.to_string()));
        if names.len() > 6 {
            let n = names.len() - 5;
            names.truncate(5);
            names.push(format!("and {n} more"));
        }
        names
    }
}

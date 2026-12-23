//! Texte, die im Editor schon anders aussehen als auf der Platte. Wer sie liest, bekommt den Stand des Editors.
use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

/// Alle Kopien teilen sich denselben Stand.
#[derive(Clone, Default)]
pub struct Unsaved(Arc<RwLock<BTreeMap<String, Arc<str>>>>);

impl Unsaved {
    /// Ganzen Stand ersetzen: Pfad im Spielordner mit `/` → Text
    pub fn replace(&self, all: BTreeMap<String, Arc<str>>) {
        *self.0.write().unwrap() = all;
    }
    pub fn all(&self) -> BTreeMap<String, Arc<str>> {
        self.0.read().unwrap().clone()
    }
    /// `None`: Auf der Platte steht dasselbe
    pub fn text(&self, rel: &str) -> Option<Arc<str>> {
        self.0.read().unwrap().get(rel).cloned()
    }
    /// Namen direkt in `dir` ergänzen
    pub(super) fn list(&self, dir: &str, ext: &str, mut have: Vec<String>) -> Vec<String> {
        let all = self.0.read().unwrap();
        let n = have.len();
        for k in all.keys() {
            let name = k.strip_prefix(dir).and_then(|k| k.strip_prefix('/')).and_then(|k| k.strip_suffix(ext));
            if let Some(n) = name.and_then(|k| k.strip_suffix('.'))
                && !n.contains('/')
                && !have.iter().any(|h| h == n)
            {
                have.push(n.into());
            }
        }
        if have.len() > n {
            have.sort();
        }
        have
    }
    /// Pfade unter `dir` ergänzen
    pub(super) fn below(&self, dir: &str, ext: &str, mut have: Vec<String>) -> Vec<String> {
        let all = self.0.read().unwrap();
        let inside = |k: &&String| k.strip_prefix(dir).is_some_and(|k| k.starts_with('/')) && k.ends_with(ext);
        have.extend(all.keys().filter(inside).cloned());
        have.sort();
        have.dedup();
        have
    }
}

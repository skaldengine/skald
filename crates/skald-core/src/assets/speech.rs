//! Lippenbewegungen aller Sprachaufnahmen des Spiels, nur Geändertes wird neu gelesen.
use super::Assets;
use anyhow::Result;
use rayon::prelude::*;
use skald_asset::speech::Lips;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Name der Aufnahme → Lippen
pub type Speech = Arc<HashMap<String, Arc<Lips>>>;
/// Kennung aller Dateien und was daraus wurde
pub(super) type Cache = Arc<Mutex<Option<(Vec<Option<String>>, Speech)>>>;

impl Assets {
    pub fn speech(&self) -> Result<Speech> {
        let all = self.cook.speeches();
        let keys: Vec<_> = all.iter().flat_map(|(n, p)| [Some(n.clone()), self.cook.lips_key(p)]).collect();
        let mut old = self.speech.lock().unwrap();
        if let Some((k, s)) = &*old
            && *k == keys
        {
            return Ok(s.clone());
        }
        let made: HashMap<_, _> =
            all.par_iter().map(|(n, p)| Ok((n.clone(), Arc::new(self.cook.lips(p)?)))).collect::<Result<_>>()?;
        let made = Arc::new(made);
        *old = Some((keys, made.clone()));
        Ok(made)
    }
}

//! Einzelne Bewegungen aussuchen: Zu „ausweichen", „getroffen" oder „hinüberklettern" gibt es mehrere Aufnahmen. Gespielt
//! wird die, die am besten zu Weg, Stoß, Höhe und zur jetzigen Haltung passt. Die Bewegungssuche fürs Gehen macht
//! `motion/matching`, hier geht es um alles, was einen Anfang und ein Ende hat.
mod beat;
mod choose;
mod now;
mod shape;
#[cfg(test)]
pub(crate) mod tests;

pub use beat::{beat, beat_at};
pub use choose::{Pick, Push, Want, choose};
pub use now::Stance;
pub(super) use shape::Shape;

use super::{
    clip::{Clip, ClipSet, Key},
    side::like,
};
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::Arc};

/// Kostet auch die beste mehr, passt keine: Dann ist besser, was die Engine selbst rechnet
pub const FITS: f32 = 12.0;

/// `[act.<name>]` in einer Figurendatei
#[derive(Clone, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct ActDesc {
    /// Namen aus `anims/`, `*` steht für beliebig viele Zeichen. Leer: alle, in deren Namen dieser vorkommt
    pub clips: Vec<String>,
    /// Jede Aufnahme gibt es auch mit vertauschten Seiten
    pub mirror: bool,
    /// Um so viel Grad dreht sich die Figur, wenn es keine Aufnahme für genau diese Richtung gibt
    pub swing: f32,
    /// Sekunden, in denen sie von der alten Bewegung in die neue kommt
    pub fade: f32,
}
impl Default for ActDesc {
    fn default() -> Self {
        Self { clips: vec![], mirror: false, swing: 30.0, fade: 0.12 }
    }
}
/// Alles, was eine Figur auf mehrere Arten kann
#[derive(Clone, Debug, Default)]
pub struct Acts(BTreeMap<String, (ActDesc, Vec<String>)>);

/// Kommt `name` Wort für Wort in `clip` vor? Ziffern am Ende eines Worts zählen nicht: „hit" passt zu `heavy_hit2_l`
fn says(clip: &str, name: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .map(|w| w.trim_end_matches(|c: char| c.is_ascii_digit()).to_owned())
            .filter(|w| !w.is_empty())
            .collect()
    };
    let (all, own) = (words(clip), words(name));
    !own.is_empty() && all.windows(own.len()).any(|w| w == own)
}
/// Dieselbe Aufnahme mit vertauschten Seiten
fn mirrored(c: &Clip, name: String) -> Clip {
    let bones = c.bones.clone().map(|mut b| {
        let other = Arc::new(b.skel.mirror());
        b.base = b.base.map(|p| Arc::new(p.mirrored(&other)));
        b.mirror = if b.mirror.is_some() { None } else { Some(other) };
        b
    });
    let turn = |k: &Key| Key { pose: k.pose.mirrored(), mv: k.mv * Vec3::new(-1.0, 1.0, 1.0), ..k.clone() };
    let keys = c.keys.iter().map(turn).collect();
    Clip { name, keys, bones, baked: Default::default(), shape: Default::default(), ..c.clone() }
}

impl Acts {
    /// Auflösen, was die Figurendatei nennt. Gespiegelte Aufnahmen kommen unter eigenem Namen zu den anderen
    pub fn load(all: &BTreeMap<String, ActDesc>, clips: &mut ClipSet, human: bool) -> Result<Self> {
        let mut out = BTreeMap::new();
        for (name, d) in all {
            ensure!(human || !d.mirror, "[act.{name}]: mirror needs a human skeleton");
            ensure!((0.0..=180.0).contains(&d.swing), "[act.{name}]: swing is an angle from 0 to 180 degrees");
            let fits = |n: &str, p: &str| if p.contains('*') { like(p, n) } else { p == n };
            for p in &d.clips {
                ensure!(
                    clips.0.keys().any(|n| fits(n, p)),
                    "[act.{name}]: no animation is called '{p}'. Available: {:?}",
                    clips.0.keys().collect::<Vec<_>>()
                );
            }
            let own = |n: &&String| match &d.clips[..] {
                [] => says(n, name),
                all => all.iter().any(|p| fits(n, p)),
            };
            let mut found: Vec<String> = clips.0.keys().filter(own).cloned().collect();
            ensure!(!found.is_empty(), "[act.{name}]: no animation has '{name}' in its name, list them under clips");
            if d.mirror {
                for n in found.clone().iter().filter(|n| !n.ends_with(MIRRORED)) {
                    let other = format!("{n}{MIRRORED}");
                    if !clips.0.contains_key(&other) {
                        let c = mirrored(&clips.0[n], other.clone());
                        clips.0.insert(other.clone(), Arc::new(c));
                    }
                    found.push(other);
                }
                found.sort();
                found.dedup();
            }
            // Jetzt ansehen, sonst stockt das erste Ausweichen
            found.iter().for_each(|n| drop(clips.0[n].shape(human)));
            out.insert(name.clone(), (d.clone(), found));
        }
        Ok(Self(out))
    }
    /// Steht das in der Figurendatei? Nur dann spielt die Engine es von selbst
    pub fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
    /// Gehört diese Animation dazu?
    pub fn holds(&self, name: &str, clip: &str) -> bool {
        self.0.get(name).is_some_and(|a| a.1.iter().any(|c| c == clip))
    }
    /// Woraus zu wählen ist. Ohne Eintrag in der Datei: alles, was so heißt
    pub fn pool(&self, clips: &ClipSet, name: &str) -> (ActDesc, Vec<Arc<Clip>>) {
        match self.0.get(name) {
            Some((d, all)) => (d.clone(), all.iter().filter_map(|n| clips.0.get(n).cloned()).collect()),
            None => {
                let own = clips.0.iter().filter(|c| says(c.0, name)).map(|c| c.1.clone());
                (ActDesc::default(), own.collect())
            }
        }
    }
}
const MIRRORED: &str = "_mirrored";

//! Aufnahmen für Skelette, die keine Menschen sind: Pferd, Drache, Roboter. Sie gelten nur für Modelle mit denselben
//! Knochen. Was hier steht, entsteht einmal beim Laden: welcher Knochen welcher ist und wie schnell jede Gangart
//! läuft. Was davon in einem Bild zu sehen ist, rechnet `play` und legt es über die errechnete Haltung.
mod fit;
mod pace;
mod play;
#[cfg(test)]
mod tests;

pub(super) use play::{Player, Stage};

use super::{
    clip::{Clip, ClipSet},
    motion::BoneClip,
    rig::Rig,
};
use anyhow::{Context, Result, bail, ensure};
use fit::Fit;
use glam::{Quat, Vec3};
use pace::Pace;
use std::sync::Arc;

/// Drehung und Ort eines Knochens
type Place = (Quat, Vec3);
/// So heißen Gangarten, wenn die Figur keine nennt
const USUAL: [&str; 5] = ["walk", "trot", "canter", "run", "gallop"];

#[derive(Debug)]
pub struct Own {
    /// Je Skelett, aus dem Aufnahmen stammen
    fits: Vec<Fit>,
    /// Gangarten, die langsamste zuerst
    paces: Vec<Pace>,
    idle: String,
    /// Hals, Kopf und was daran hängt. Nur das bewegen Animationen mit `upper`
    front: Vec<bool>,
    /// Knochen, die einem Blick folgen, mit ihrem Anteil
    gaze: Vec<(usize, f32)>,
}
impl Own {
    /// `gaits`: Namen aus der Datei der Figur. `None`: Es gibt keine Aufnahmen, dann kostet das alles nichts
    pub fn new(rig: &Rig, clips: &ClipSet, idle: &str, gaits: Option<&[String]>) -> Result<Option<Arc<Self>>> {
        let named = gaits.unwrap_or_default();
        let mut own = Self {
            fits: vec![],
            paces: vec![],
            idle: idle.into(),
            front: front(rig),
            gaze: rig.beast.as_ref().map_or(vec![], |p| {
                let each = 0.55 / p.neck.len().max(1) as f32;
                p.neck.iter().map(|b| (*b, each)).chain(p.head.map(|b| (b, 0.45))).collect()
            }),
        };
        for c in clips.0.values() {
            let Some(b) = &c.bones else { continue };
            let what = || format!("animation '{}'", c.name);
            ensure!(!c.upper || own.front.contains(&true), "{}: upper needs an animal with a neck or a head", what());
            if own.fit(b).is_none() {
                own.fits.push(Fit::new(rig, &b.skel).with_context(what)?);
            }
        }
        if own.fits.is_empty() {
            ensure!(named.is_empty(), "[beast] gaits: '{}' has no motion in anims/, so it cannot be a gait", named[0]);
            return Ok(None);
        }
        let Some(plan) = &rig.beast else { return Ok(Some(Arc::new(own))) };
        let recorded = |n: &str| clips.0.get(n).filter(|c| c.bones.is_some());
        for n in named {
            let Some(c) = recorded(n) else {
                let all: Vec<&String> = clips.0.iter().filter(|c| c.1.bones.is_some()).map(|c| c.0).collect();
                bail!("[beast] gaits: there is no animation '{n}' with a motion. Available: {all:?}");
            };
            let p = Pace::new(rig, plan, own.fit(c.bones.as_ref().unwrap()).unwrap(), c);
            own.paces.push(p.with_context(|| {
                format!(
                    "[beast] gaits: no foot pushes back in '{n}', so its speed is unknown. Give it speed = … in m/s"
                )
            })?);
        }
        if gaits.is_none() {
            // Was keiner nennt, darf auch etwas anderes sein als eine Gangart
            for c in USUAL.iter().filter_map(|n| recorded(n)) {
                let p = own.fit(c.bones.as_ref().unwrap()).and_then(|f| Pace::new(rig, plan, f, c));
                own.paces.extend(p);
            }
        }
        own.paces.sort_by(|a, b| a.speed.total_cmp(&b.speed));
        Ok(Some(Arc::new(own)))
    }
    fn fit(&self, b: &BoneClip) -> Option<&Fit> {
        let same = self.fits.iter().find(|f| Arc::ptr_eq(&f.skel, &b.skel));
        // Nach dem Neuladen läuft vielleicht noch eine Animation von vorher
        same.or_else(|| self.fits.iter().find(|f| f.skel == b.skel))
    }
}
/// Hals, Kopf, Kiefer, Ohren und alles, was daran hängt
fn front(rig: &Rig) -> Vec<bool> {
    let Some(p) = &rig.beast else { return vec![false; rig.bind.len()] };
    let mut out: Vec<bool> = vec![];
    for b in 0..rig.bind.len() {
        let up = rig.parent[b] >= 0 && out[rig.parent[b] as usize];
        out.push(up || p.neck.contains(&b) || p.head == Some(b));
    }
    out
}
/// Stelle in der Animation zur Zeit `t`: im Kreis oder am Ende stehen bleiben
fn moment(c: &Clip, t: f32) -> f32 {
    if c.looped { t.rem_euclid(c.len.max(1e-3)) } else { t.clamp(0.0, c.len) }
}
/// Ein Knochen, von seinem Elternknochen aus gesehen
fn within(up: Place, b: Place) -> Place {
    let back = up.0.inverse();
    (back * b.0, back * (b.1 - up.1))
}

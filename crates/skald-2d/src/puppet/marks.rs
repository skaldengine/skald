//! Was ein Skript an einer Figur gedreht, wohin es sie greifen ließ und welche Teile es tauschte. Mit Namen statt
//! Nummern, damit ein Spielstand auch zu einer Figur passt, die inzwischen einen Knochen mehr hat.
use super::{Puppet, Rig};
use crate::Clip;
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Marks {
    /// Knochen und Grad
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub turn: BTreeMap<String, f32>,
    /// `[reach.x]` und das Ziel in der Welt
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub reach: BTreeMap<String, [f32; 2]>,
    /// Teil und das, dessen Bild statt seinem zu sehen ist, leer = keines
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub part: BTreeMap<String, String>,
    /// Bewegung, die ohne Ende über der anderen liegt. Eine einmalige ist nach dem Laden vorbei
    #[serde(skip_serializing_if = "String::is_empty")]
    pub over: String,
}
impl Marks {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
impl Rig {
    pub fn marks(&self, p: &Puppet, clips: &[Clip]) -> Marks {
        let turned = p.bones.iter().zip(&self.add).filter(|b| *b.1 != 0.0);
        let aimed = p.reaches.iter().zip(&self.targets);
        let worn = p.parts.iter().zip(&self.worn);
        let image = |w: Option<usize>| w.map_or(String::new(), |i| p.parts[i].name.clone());
        let over = self.over.as_ref().filter(|_| !self.leaves()).and_then(|o| clips.get(o.clip));
        Marks {
            turn: turned.map(|(b, a)| (b.name.clone(), (a.to_degrees() * 100.0).round() / 100.0)).collect(),
            reach: aimed.filter_map(|(r, t)| Some((r.name.clone(), (*t)?.to_array()))).collect(),
            part: worn.filter_map(|(q, w)| Some((q.name.clone(), image((*w)?)))).collect(),
            over: over.filter(|c| !c.once).map_or(String::new(), |c| c.name.clone()),
        }
    }
    /// Genau so herrichten. Was es an dieser Figur nicht gibt, fällt weg
    pub fn set_marks(&mut self, p: &Puppet, clips: &[Clip], m: &Marks) {
        for (b, a) in p.bones.iter().zip(&mut self.add) {
            *a = m.turn.get(&b.name).map_or(0.0, |d| d.to_radians());
        }
        for (r, t) in p.reaches.iter().zip(&mut self.targets) {
            *t = m.reach.get(&r.name).map(|v| Vec2::from(*v)).filter(|v| v.is_finite());
        }
        for (q, w) in p.parts.iter().zip(&mut self.worn) {
            *w = match m.part.get(&q.name).map(String::as_str) {
                None => None,
                Some("") => Some(None),
                Some(n) => p.part(n).map(Some),
            };
        }
        let over = clips.iter().zip(&p.motions).position(|(c, o)| o.over && c.name == m.over);
        if over.is_some() || self.over.is_some() {
            self.play_over(over, false);
        }
    }
}

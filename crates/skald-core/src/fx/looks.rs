//! Shader des Spiels an Teilchen: eine Tabelle, auf die ihre Arten zeigen, solange eines davon lebt. Eine Quelle, die
//! ein Skript mit `fx:shade` ändert, hat darin ihren eigenen Platz: So ändern sich auch Teilchen, die schon fliegen.
use super::Fx;
use crate::effects::EmitterDesc;
use anyhow::{Result, ensure};
use skald_render::{OwnLook, Shade};

/// Mehr verschiedene zugleich wären ein Fehler im Skript
const MOST: usize = 512;

/// Eine Quelle und welcher ihrer Ausstoßer
pub(super) type Who = Option<(u32, usize)>;
struct Slot {
    look: OwnLook,
    who: Who,
    until: f64,
}
#[derive(Default)]
pub(super) struct Looks(Vec<Slot>);

impl Looks {
    /// Platz ab 1, bis zur Zeit `until`. 0 = die Engine zeichnet
    pub fn place(&mut self, e: &EmitterDesc, who: Who, now: f64, until: f64) -> Result<u32> {
        if e.shader.is_empty() {
            return Ok(0);
        }
        let same = |s: &Slot| s.who == who && s.look.shader == e.shader && (who.is_some() || s.look.values == e.values);
        if let Some(k) = self.0.iter().position(same) {
            let s = &mut self.0[k];
            s.until = s.until.max(until);
            if who.is_some() {
                s.look.values.clone_from(&e.values);
            }
            return Ok(k as u32 + 1);
        }
        let new = Slot { look: OwnLook { shader: e.shader.clone(), values: e.values.clone() }, who, until };
        let k = match self.0.iter().position(|s| s.until < now) {
            Some(k) => {
                self.0[k] = new;
                k
            }
            None => {
                ensure!(self.0.len() < MOST, "more than {MOST} different values for shaders of particles at once");
                self.0.push(new);
                self.0.len() - 1
            }
        };
        Ok(k as u32 + 1)
    }
    /// Die Quellen von bisher gibt es nicht mehr, ihre Teilchen schon
    pub fn orphan(&mut self) {
        self.0.iter_mut().for_each(|s| s.who = None);
    }
    pub fn view(&self) -> Vec<OwnLook> {
        self.0.iter().map(|s| s.look.clone()).collect()
    }
}
impl Fx {
    /// Werte einer Quelle oder Spur ändern. Leer = zurück zu denen aus der Datei
    pub fn shade(&mut self, hit: impl Fn(u32, Option<u32>) -> bool, new: &Shade) {
        for s in self.sources.iter_mut().filter(|s| hit(s.id, s.follow)) {
            if new.is_empty() {
                s.values.clear();
            }
            s.values.extend(new.clone());
            let mine = self.stock.looks.0.iter_mut().filter_map(|l| Some((l.who.filter(|w| w.0 == s.id)?.1, l)));
            for (k, l) in mine {
                let Some(e) = s.effect.emitter.get(k) else { continue };
                l.look.values = e.values.clone();
                l.look.values.extend(s.values.clone());
            }
        }
        for t in self.trails.iter_mut().filter(|t| hit(t.id, None)) {
            t.shade(new);
        }
    }
    /// Shader an diesen Quellen und Spuren
    pub fn shaders(&self, hit: impl Fn(u32, Option<u32>) -> bool) -> Vec<String> {
        let sources = self.sources.iter().filter(|s| hit(s.id, s.follow)).flat_map(|s| &s.effect.emitter);
        let trails = self.trails.iter().filter(|t| hit(t.id, None)).map(|t| t.shader());
        let all = sources.map(|e| &e.shader).chain(trails);
        all.filter(|s| !s.is_empty()).cloned().collect()
    }
}

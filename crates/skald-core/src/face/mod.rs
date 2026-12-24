//! Gesichter: Ausdrücke, Blick, Lippen und Eigenleben mischen sich zu Reglern, die Formziele und Augen bewegen.
//! Läuft nach der Haltung des Körpers und legt sich darüber. Zufall kommt aus einer eigenen Quelle je Gesicht.
mod controls;
mod desc;
mod gaze;
mod life;
mod sum;
mod talk;
#[cfg(test)]
mod tests;

pub use controls::Controls;
pub use desc::{FaceDesc, FaceKind};
pub use talk::Talk;

use crate::scene::Rng;
use anyhow::{Context, Result, ensure};
use gaze::Gaze;
use glam::{Quat, Vec3};
use life::Life;
use std::sync::Arc;
use sum::Sum;

/// Werte der Haut neben den Formen
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub wet: f32,
    pub tears: f32,
    pub flush: f32,
    pub pupil: f32,
}
impl Default for Skin {
    fn default() -> Self {
        Self { wet: 0.0, tears: 0.0, flush: 0.0, pupil: 1.0 }
    }
}

/// Ein laufender Ausdruck
#[derive(Clone, Debug)]
struct Mood {
    name: String,
    now: f32,
    /// `now`, nur weicher
    seen: f32,
    goal: f32,
    /// Änderung je Sekunde
    rate: f32,
}

/// Was der Körper dem Gesicht sagt
pub struct See {
    pub dt: f32,
    /// Lage des Kopfes in der Welt
    pub head: (Quat, Vec3),
    /// Mitte beider Augen in der Welt
    pub eyes: [Vec3; 2],
    /// Richtung des Körpers
    pub body: Quat,
    /// Worauf die Figur blickt
    pub target: Option<Vec3>,
}

#[derive(Clone)]
pub struct Face {
    pub kind: Arc<FaceKind>,
    /// Knochen der Augen
    pub bones: [Option<usize>; 2],
    moods: Vec<Mood>,
    /// Was ein Skript unmittelbar einstellt: Ziel und jetziger Wert je Regler
    own: Vec<(f32, f32)>,
    v: Vec<f32>,
    pub morphs: Vec<f32>,
    pub folds: [f32; 16],
    want: Skin,
    pub skin: Skin,
    pub talk: Option<Talk>,
    gaze: Gaze,
    life: Life,
    rng: Rng,
    /// Drehung der Augen gegen den Kopf
    pub eyes: [Quat; 2],
    /// Zusätzliche Haltung des Kopfes: Nicken, Neigen, Atmen
    pub head: Quat,
}

/// Anteil, um den man sich in `dt` seinem Ziel nähert
fn near(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
fn degrees(a: [f32; 3]) -> Quat {
    crate::scene::quat_deg(a)
}

impl Face {
    /// Gleiche Figur in gleicher Szene, gleiches Blinzeln
    pub fn seed(&mut self, seed: u64) {
        self.rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x6765_7369_6368_7400);
        (self.gaze, self.life) = (Gaze::new(&mut self.rng), Life::new(&self.kind.desc.life, &mut self.rng));
    }
    /// Die Datei hat sich geändert. Was gerade läuft, läuft weiter, soweit es das noch gibt.
    pub fn renew(&mut self, kind: Arc<FaceKind>) {
        self.own.resize(kind.controls.len(), (0.0, 0.0));
        self.v.resize(kind.controls.len(), 0.0);
        self.moods.retain(|m| kind.expressions.contains_key(&m.name));
        self.kind = kind;
    }
    /// `bone`: Nummer eines Knochens nach seinem Namen
    pub fn new(kind: Arc<FaceKind>, bone: impl Fn(&str) -> Option<usize>) -> Self {
        let n = kind.controls.len();
        let mut rng = Rng(0);
        Self {
            bones: [0, 1].map(|k| bone(&kind.desc.eyes.bones[k])),
            moods: vec![],
            own: vec![(0.0, 0.0); n],
            v: vec![0.0; n],
            morphs: vec![],
            folds: [0.0; 16],
            want: Skin::default(),
            skin: Skin::default(),
            talk: None,
            gaze: Gaze::new(&mut rng),
            life: Life::new(&kind.desc.life, &mut rng),
            rng,
            eyes: [Quat::IDENTITY; 2],
            head: Quat::IDENTITY,
            kind,
        }
    }
    /// Ausdruck mit Stärke und Überblendzeit. Mehrere bestehen nebeneinander, Stärke 0 beendet einen.
    pub fn express(&mut self, name: &str, strength: f32, fade: f32) -> Result<()> {
        ensure!(
            self.kind.expressions.contains_key(name),
            "the face has no expression '{name}'. Available: {:?}",
            self.kind.expressions.keys().collect::<Vec<_>>()
        );
        ensure!(strength.is_finite(), "the strength of the expression '{name}' is not a number");
        let fade = fade.max(1.0 / 60.0);
        match self.moods.iter_mut().find(|m| m.name == name) {
            Some(m) => (m.goal, m.rate) = (strength, (strength - m.now).abs() / fade),
            None => self.moods.push(Mood {
                name: name.into(),
                now: 0.0,
                seen: 0.0,
                goal: strength,
                rate: strength.abs() / fade,
            }),
        }
        Ok(())
    }
    /// Alle Ausdrücke ausblenden
    pub fn relax(&mut self, fade: f32) {
        for m in &mut self.moods {
            (m.goal, m.rate) = (0.0, m.now.abs() / fade.max(1.0 / 60.0));
        }
    }
    /// Regler, FACS-Einheit oder `wet`, `tears`, `flush`, `pupil` unmittelbar einstellen
    pub fn set(&mut self, name: &str, value: f32) -> Result<()> {
        ensure!(value.is_finite(), "{name} needs a number");
        match name {
            "wet" => self.want.wet = value.clamp(0.0, 1.0),
            "tears" => self.want.tears = value.clamp(0.0, 1.0),
            "flush" => self.want.flush = value.clamp(-1.0, 1.0),
            "pupil" => self.want.pupil = value.clamp(0.4, 1.8),
            _ => {
                for (i, w) in self.kind.controls.find(name).context("setting a face value")? {
                    self.own[i].0 = value * w;
                }
            }
        }
        Ok(())
    }
    /// Jetziger Wert eines Reglers
    pub fn get(&self, name: &str) -> Result<f32> {
        Ok(match name {
            "wet" => self.skin.wet,
            "tears" => self.skin.tears,
            "flush" => self.skin.flush,
            "pupil" => self.skin.pupil,
            _ => {
                let c = &self.kind.controls;
                let mean = |m: &[(usize, f32)]| m.iter().map(|m| self.v[m.0]).sum::<f32>() / m.len().max(1) as f32;
                let m = c.find(name)?;
                // Netze dürfen halbieren, was ARKit nur im Ganzen kennt: beides wirkt zusammen
                let halves = c.pair(name).filter(|p| m.iter().all(|m| !p.contains(&m.0)));
                mean(&m) + halves.map_or(0.0, |p| mean(&p.map(|i| (i, 1.0))))
            }
        })
    }

    pub fn step(&mut self, s: &See) {
        let (kind, dt) = (self.kind.clone(), s.dt);
        let mut sum = Sum::default();
        let said = self.talk.as_mut().map(|t| t.step(dt)).unwrap_or_default();
        self.mix_moods(&kind, dt, said.on, &mut sum);
        if self.talk.as_ref().is_some_and(Talk::over) {
            self.talk = None;
        }
        self.speak(&kind, &said);
        for (v, (goal, now)) in self.v.iter_mut().zip(&mut self.own) {
            *now += (*goal - *now) * near(18.0, dt);
            *v += *now;
        }
        let g = self.gaze.step(s, &kind.desc.eyes, &sum, kind.desc.life.saccades, said.on, &mut self.rng);
        self.eyes = g.eyes;
        let l = self.life.step(dt, &kind.desc.life, &sum, &g, said.on, &mut self.rng);
        self.alive(&kind, &l, &g);
        let nod = said.stress * kind.desc.speech.stress;
        let h = sum.head;
        self.head = degrees([h[0] + g.head[0] + l.head[0], h[1] + g.head[1] + l.head[1] - nod * 4.5, h[2] + l.head[2]]);
        self.v.iter_mut().for_each(|v| *v = v.clamp(-0.2, 1.0));
        kind.controls.morphs(&self.v, &mut self.morphs);
        for (o, m) in self.folds.iter_mut().zip(&kind.folds) {
            *o = m.iter().map(|(i, w)| self.v[*i].max(0.0) * w).sum::<f32>().clamp(0.0, 1.0);
        }
        self.tone(&sum, dt);
    }
    /// Ausdrücke weiterblenden und auf die Regler legen
    fn mix_moods(&mut self, kind: &FaceKind, dt: f32, talk: f32, sum: &mut Sum) {
        self.v.fill(0.0);
        for m in &mut self.moods {
            let d = m.goal - m.now;
            m.now += d.clamp(-m.rate * dt, m.rate * dt);
            // Zweite Stufe rundet Anfang und Ende der Blende
            m.seen += (m.now - m.seen) * near(16.0, dt);
            let w = m.seen;
            let e = &kind.expressions[&m.name];
            let left = 1.0 - talk * (1.0 - e.desc.talk.unwrap_or(1.0));
            e.shape.iter().for_each(|(i, k)| self.v[*i] += k * w * left);
            sum.add(&e.desc, w);
        }
        self.moods.retain(|m| m.goal != 0.0 || m.seen.abs() > 1e-4);
    }
    /// Lippen und Kiefer. Ein Ausdruck gibt den Mund frei, solange die Figur spricht.
    fn speak(&mut self, kind: &FaceKind, said: &talk::Said) {
        if said.on <= 0.0 {
            return;
        }
        for (v, n) in self.v.iter_mut().zip(kind.controls.names()) {
            if n.starts_with("mouth") || n.starts_with("jaw") {
                *v *= 1.0 - 0.4 * said.on;
            }
        }
        for (mix, w) in kind.speech.iter().zip(said.lips) {
            mix.iter().for_each(|(i, k)| self.v[*i] += k * w * kind.desc.speech.strength);
        }
        let up = said.stress * kind.desc.speech.stress;
        for (n, w) in [("browInnerUp", 0.32), ("browOuterUp", 0.24), ("eyeWide", 0.1)] {
            kind.controls.pair(n).iter().flatten().for_each(|i| self.v[*i] += up * w);
        }
    }
    /// Lidschlag, Lider zum Blick, Atem und winzige Bewegungen
    fn alive(&mut self, kind: &FaceKind, l: &life::Now, g: &gaze::Now) {
        let c = &kind.controls;
        let mut put = |n: &str, side: usize, w: f32, max: bool| {
            if let Some(p) = c.pair(n) {
                let v = &mut self.v[p[side]];
                *v = if max { v.max(w) } else { *v + w };
            }
        };
        for (k, [right, up]) in g.look.into_iter().enumerate() {
            // Nach innen heißt für das linke Auge nach rechts
            let inward = if k == 0 { right } else { -right };
            put("eyeLookIn", k, inward.max(0.0), false);
            put("eyeLookOut", k, (-inward).max(0.0), false);
            put("eyeLookUp", k, up.max(0.0), false);
            put("eyeLookDown", k, (-up).max(0.0), false);
            // Gesenkte Lider haben weniger Weg, sonst schiebt sich das obere über das untere
            put("eyeBlink", k, l.lid * (1.0 - 0.3 * (-up).max(0.0)), true);
            put("eyeSquint", k, l.lid * 0.12 + l.brow[k] * 0.05, false);
            put("browDown", k, l.brow[k].max(0.0) * 0.06, false);
            put("browOuterUp", k, (-l.brow[k]).max(0.0) * 0.07, false);
            put("mouthSmile", k, l.mouth[k].max(0.0) * 0.035, false);
            put("mouthPress", k, (-l.mouth[k]).max(0.0) * 0.06, false);
            put("noseSneer", k, l.breath.max(0.0) * 0.045, false);
        }
        put("jawOpen", 0, l.breath.abs() * 0.008, false);
        put("browInnerUp", 0, l.brow[2].max(0.0) * 0.05, false);
    }
    /// Farbe und Nässe gehen langsam
    fn tone(&mut self, sum: &Sum, dt: f32) {
        let (w, s) = (self.want, &mut self.skin);
        let go = |a: &mut f32, b: f32, rate: f32| *a += (b - *a).clamp(-rate * dt, rate * dt);
        go(&mut s.wet, w.wet, 0.6);
        let pace = if w.tears > s.tears { 0.22 } else { 0.1 };
        go(&mut s.tears, w.tears, pace);
        go(&mut s.flush, (w.flush + sum.flush).clamp(-1.0, 1.0), 0.5);
        s.pupil += (w.pupil * (1.0 + sum.pupil) - s.pupil) * near(2.5, dt);
    }
}

//! Ein Klang, der gerade läuft, hörbar oder nicht.
use super::{
    book::{Book, SoundRule},
    shape::Shape,
};
use crate::acoustics::{Heard, Route};
use glam::Vec3;
use skald_sound::{
    mixer::{ECHOES, Params, Tap},
    synth,
};
use std::sync::Arc;

/// Wem ein Dauerklang gehört. Daran wird er wiedererkannt
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Owner {
    /// Einmaliger Klang
    Nobody,
    /// Schlüssel aus einem Skript
    Key(String),
    /// Quelle Nummer, Ding, Hälfte
    Spot(u32, u32, i8),
    /// Grundgeräusch Nummer, Anteil durch Öffnungen
    Bed(usize, bool),
    /// Schlüssel aus einem Skript, von draußen, Anteil durch Öffnungen
    Air(String, bool),
    /// Die eine Sprachaufnahme
    Voice,
    /// Mitspieler auf diesem Platz
    Caller(usize),
    /// Bewegtes Ding
    Body(u32),
}
#[derive(Clone, Debug)]
pub(super) enum Clip {
    File {
        name: String,
        version: usize,
    },
    Synth {
        kind: String,
        seed: u32,
    },
    /// Was der Mitspieler auf diesem Platz gerade sagt
    Live(usize),
}
#[derive(Clone, Debug)]
pub(super) enum Place {
    /// Überall gleich, wie aufgenommen
    Flat,
    At(Vec3),
    /// Am Ding mit dieser Nummer, versetzt
    On(u32, Vec3),
    Along(Arc<Shape>, i8),
    /// Von draußen herein, wo es offen ist
    Outside,
}
pub(super) struct Item {
    pub owner: Owner,
    pub name: String,
    pub clip: Clip,
    pub rule: Arc<SoundRule>,
    pub bus: usize,
    pub bus_name: String,
    pub place: Place,
    /// Lautstärke des Klangs selbst, mit Zufall
    pub gain: f32,
    pub pitch: f32,
    pub values: [f32; 4],
    pub size: Option<f32>,
    pub range: f32,
    /// Leiser macht die Entfernung ihn nicht
    pub least: f32,
    pub priority: f32,
    /// Nur so laut, wie man selbst unter freiem Himmel steht
    pub sky: bool,
    /// Lautstärke des Auftrags: jetzt, Ziel, Änderung je Sekunde
    pub level: f32,
    pub goal: f32,
    pub rate: f32,
    pub looped: bool,
    pub clock: f32,
    /// In diesem Bild gekommen: Seine Zeit läuft erst ab dem nächsten
    pub fresh: bool,
    /// So lange wartet er schon auf seine Datei
    pub held: f32,
    /// Beginnt erst dann
    pub wait: f32,
    pub length: f32,
    pub leaving: bool,
    /// Darf nach einem nahtlosen Szenenwechsel noch so lange weiterlaufen
    pub left: Option<f32>,
    /// Nummer im Mischer, solange er wirklich gerechnet wird
    pub voice: Option<u32>,
    pub sent: Params,
    pub shaped: [f32; 4],
    pub route: Route,
    pub heard: Heard,
    pub taps: [Tap; ECHOES],
    /// Letzter Ort und Tempo auf den Hörer zu
    pub at: Option<Vec3>,
    pub doppler: f32,
    /// Lautstärke und Tonhöhe aus den Werten, denen er folgt (`by`)
    pub followed: [f32; 2],
    /// Geschätzte Lautstärke beim Hörer
    pub loud: f32,
    pub turn: u32,
}
impl Item {
    pub fn is_keyed(&self) -> bool {
        matches!(self.owner, Owner::Key(_) | Owner::Air(..))
    }
    pub fn is_key(&self, key: &str) -> bool {
        matches!(&self.owner, Owner::Key(k) | Owner::Air(k, _) if k == key)
    }
    /// Ein gerechneter Schlag: Hört ihn niemand, wenn er fällt, ist er vorbei
    pub fn is_struck(&self) -> bool {
        !self.looped && matches!(&self.clip, Clip::Synth { kind, .. } if synth::ends(kind))
    }
    pub fn leave(&mut self, fade: f32) {
        self.leaving = true;
        self.fade_to(0.0, fade);
        // Auch wer schon fast still war, muss ganz unten ankommen
        self.goal = 0.0;
    }
    pub fn fade_to(&mut self, goal: f32, secs: f32) {
        if (goal - self.goal).abs() > 1e-4 || self.rate == 0.0 {
            self.goal = goal;
            self.rate = (goal - self.level).abs() / secs.max(0.005);
        }
    }
    /// Neue Regeln aus einer geänderten `sound.toml`
    pub fn adopt(&mut self, b: &Book) {
        if let Some(r) = b.sound.get(&self.name) {
            self.rule = Arc::new(r.clone());
        }
        self.bus = b.desk.bus(&self.bus_name).unwrap_or(0);
    }
    /// Lautstärke ohne die Entfernung
    pub fn own(&self) -> f32 {
        self.gain * self.level * self.followed[0]
    }
}

//! Was zwischen Skript und Programm hin- und hergeht: Einstellungen, Zeiger, Vibration, Warten auf eine Taste.
use super::{Machine, Settings};
use crate::{input::Device, texts::Texts};
use std::sync::Arc;

/// Vibration: starker und schwacher Motor, 0 bis 1, und wie lange (s)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rumble {
    pub strong: f32,
    pub weak: f32,
    pub secs: f32,
    /// Nur dieser Controller, ab 0. `None`: alle
    pub pad: Option<u8>,
}
/// Messwerte für die Anzeige im Menü. Kein Teil des Spiels: beim Nachspielen sind sie andere
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub gpu_ms: f32,
    pub fps: f32,
    /// Grafikspeicher in MB: belegt und vorhanden
    pub memory: [f32; 2],
    /// Gerechnete und gezeigte Auflösung
    pub render: [u32; 2],
    pub output: [u32; 2],
}
#[derive(Clone, Debug, Default)]
pub struct Desk {
    pub settings: Settings,
    pub machine: Arc<Machine>,
    pub stats: Stats,
    /// Hier spielt jemand das fertige Spiel. Aufnahmen, Bots und Dev-Modus fragen nicht nach der Sprache des Rechners
    pub player: bool,
    /// Das Skript braucht den Mauszeiger
    pub cursor: bool,
    /// Ein Menü hat die Eingabe an sich genommen, für den Rest dieses Bildes sieht das Spiel keine
    pub seized: bool,
    /// Unschärfe hinter Menüs, 0 bis 1
    pub backdrop: f32,
    /// Eingaben auch je Gerät liefern
    pub apart: bool,
    /// Namen der Controller, soweit das Fenster sie kennt
    pub pads: [String; 4],
    pub rumble: Vec<Rumble>,
    /// Auf die nächste Taste dieses Geräts warten, statt sie auszuwerten
    pub listen: Option<Device>,
    pub heard: Option<String>,
    /// Um so viel weniger Pflanzen und Teilchen zeigt das Bild, 0 = alle. Das Spiel selbst ändert sich nicht
    pub fewer: [f32; 2],
    /// Ferne Leute und Schwärme als ein Feld zeichnen, `quality.crowd`
    pub crowd: bool,
    /// So viele Feuer und Rauchquellen in der Nähe strömen auf der Karte, `quality.smoke`
    pub flows: usize,
    /// Die Karte soll neu gemessen werden
    pub detect: bool,
}
impl Desk {
    /// In die nächste Szene mitnehmen, was dem Spieler gehört
    pub fn carry(&mut self, old: &Desk) {
        (self.settings, self.machine) = (old.settings.clone(), old.machine.clone());
        (self.stats, self.detect, self.fewer, self.crowd) = (old.stats, old.detect, old.fewer, old.crowd);
        self.flows = old.flows;
        (self.player, self.apart, self.pads) = (old.player, old.apart, old.pads.clone());
    }
    pub fn fresh(&self) -> bool {
        self.player && !self.settings.saved.welcomed
    }
    /// Sprache, in der es spricht: die Wahl des Spielers, die seines Rechners, die des Spiels
    pub fn language(&self, t: &Texts) -> String {
        let s = &self.settings;
        let known = |l: &&str| t.languages.iter().any(|x| x == l);
        let own = (self.player || s.chosen("game.language")).then(|| s.language()).filter(known);
        own.unwrap_or(&t.source).into()
    }
    /// Öffnungswinkel samt Wunsch des Spielers. Teleaufnahmen bleiben, wie sie gedacht sind
    pub fn fov(&self, fov: f32) -> f32 {
        let own = self.settings.fov();
        if own == 0.0 { fov } else { fov + own * ((fov - 20.0) / 20.0).clamp(0.0, 1.0) }
    }
    /// Knopfsymbole wie bei PlayStation?
    pub fn playstation(&self) -> bool {
        match self.settings.get("controls.glyphs").text() {
            "playstation" => true,
            "xbox" => false,
            _ => self.machine.playstation,
        }
    }
}

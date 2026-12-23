//! Was die Welt nach außen meldet: Ereignisse für Skripte, Befehle an den Ton.
use glam::Vec3;
use serde::Serialize;

/// Was in einem Schritt passiert ist. Skripte reagieren darauf.
#[derive(Clone, Debug)]
pub enum Event {
    Anim {
        entity: u32,
        name: String,
        value: f32,
    },
    Done {
        entity: u32,
        clip: String,
    },
    Hit {
        entity: u32,
        target: u32,
        key: u32,
        pos: Vec3,
        dir: Vec3,
    },
    /// `on`: Ding unter dem Fuß, 0 = Gelände
    Step {
        entity: u32,
        pos: Vec3,
        force: f32,
        on: u32,
    },
    /// Wege und Sinne: angekommen, entdeckt, gehört. `kind` ist der Name des Ereignisses im Skript
    Note {
        kind: &'static str,
        who: u32,
        by: u32,
        pos: Vec3,
        name: String,
        value: f32,
    },
    /// Eine Zone ist jetzt da oder geht gerade
    Zone {
        name: String,
        here: bool,
    },
}

#[derive(Clone, Debug, Serialize)]
pub enum AudioCmd {
    Play {
        name: String,
        pos: Option<Vec3>,
        vol: f32,
        pitch: f32,
        range: f32,
    },
    /// Dauerklang unter einem Schlüssel. `vol` = 0 blendet aus.
    Loop {
        key: String,
        name: String,
        vol: f32,
        fade: f32,
        pos: Option<Vec3>,
        range: f32,
    },
    /// Nahtlos in der nächsten Szene: Dauerklänge, die sie nicht bald selbst nennt, blenden aus
    Pass,
    StopAll {
        fade: f32,
    },
}

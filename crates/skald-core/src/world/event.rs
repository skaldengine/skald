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
    /// Etwas Loses schlägt aufs Wasser, `speed` in m/s
    Splash {
        entity: u32,
        pos: Vec3,
        speed: f32,
        size: f32,
    },
    /// Eine Einstellung ist jetzt anders. Abschnitt oder leer: mehrere
    Setting {
        key: String,
    },
    /// Klettern, springen, schwimmen: was beginnt oder geschah, dazu Höhe und Tempo
    Traverse {
        entity: u32,
        what: &'static str,
        value: f32,
        speed: f32,
    },
    /// Eine Figur beginnt zu sprechen. `text` für Untertitel, leer = keiner
    Say {
        entity: u32,
        sound: String,
        text: String,
        secs: f32,
    },
    /// Eine Zone ist jetzt da oder geht gerade
    Zone {
        name: String,
        here: bool,
    },
    /// Blitz: Ort am Boden, Entfernung zur Kamera, schlägt er ein?
    Lightning {
        pos: Vec3,
        distance: f32,
        ground: bool,
    },
    /// Sein Donner kommt jetzt bei der Kamera an
    Thunder {
        pos: Vec3,
        distance: f32,
        volume: f32,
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
    /// Sprachaufnahme, die vorige bricht ab
    Voice {
        file: std::path::PathBuf,
        pos: Option<Vec3>,
        vol: f32,
    },
    VoiceStop,
    /// Nahtlos in der nächsten Szene: Dauerklänge, die sie nicht bald selbst nennt, blenden aus
    Pass,
    StopAll {
        fade: f32,
    },
}

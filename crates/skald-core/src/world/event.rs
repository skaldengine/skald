//! Was die Welt nach außen meldet: Ereignisse für Skripte, Befehle an den Ton.
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_sound::mixer::Grid;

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
    /// Texte erscheinen jetzt in einer anderen Sprache
    Language {
        now: String,
    },
    /// Etwas Loses schlägt aufs Wasser, `speed` in m/s
    Splash {
        entity: u32,
        pos: Vec3,
        speed: f32,
        size: f32,
    },
    /// Die Vorführung ist bei einer Bemerkung angekommen, "end" = vorbei
    Tape {
        name: String,
        data: serde_json::Value,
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
    /// Zwei Figuren tun etwas zusammen: getroffen, fertig oder auseinander
    Pair {
        name: String,
        a: u32,
        b: u32,
        what: &'static str,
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
    /// Eine Kamera ist jetzt in dieser Gegend des Landes oder hat sie verlassen. `view`: welche, ab 0
    Region {
        name: String,
        here: bool,
        view: usize,
    },
    /// Eine Simulation meldet etwas: `kind` ist die Tabelle, `count` wie viele es auf einmal waren
    Sim {
        kind: String,
        id: u64,
        pos: Vec3,
        name: String,
        count: u32,
    },
    /// Der Server lehnt ab, worum dieser Mitspieler die Simulation bat
    Refused {
        what: String,
        why: String,
    },
    /// Etwas aus der Physik
    Stir(super::Stir),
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

/// Wo und wie ein Klang klingt. Was fehlt, sagt `sound.toml`
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ring {
    pub pos: Option<Vec3>,
    /// Bleibt an diesem Ding, `pos` ist dann der Abstand zu ihm
    #[serde(skip_deserializing)]
    pub on: Option<u32>,
    /// Fluss oder Kante: Der Klang kommt vom ganzen Weg
    pub path: Vec<Vec3>,
    pub vol: Option<f32>,
    pub pitch: Option<f32>,
    /// Hörweite in Metern
    pub range: Option<f32>,
    pub size: Option<f32>,
    /// Leiser macht die Entfernung ihn nicht: 0.3 für Stimmen, die man verstehen muss
    pub least: Option<f32>,
    /// Dauerklang, der draußen überall klingt und drinnen nur aus den Öffnungen kommt
    pub outside: bool,
    pub bus: Option<String>,
    pub priority: Option<f32>,
    /// Werte eines gerechneten Klangs
    pub values: Option<[f32; 4]>,
    /// Erst nach so vielen Sekunden
    pub delay: f32,
}
impl Ring {
    /// Nur Zahlen? Eine, die keine ist, bliebe im Ton für immer
    pub fn is_whole(&self) -> bool {
        let one = [self.vol, self.pitch, self.range, self.size, self.least, self.priority, Some(self.delay)];
        one.into_iter().flatten().chain(self.values.into_iter().flatten()).all(f32::is_finite)
            && self.pos.iter().chain(&self.path).all(|p| p.is_finite())
    }
    pub fn at(pos: Vec3, vol: f32, pitch: f32, range: f32) -> Self {
        Self { pos: Some(pos), vol: Some(vol), pitch: Some(pitch), range: Some(range), ..Default::default() }
    }
}
#[derive(Clone, Debug, Serialize)]
pub enum AudioCmd {
    Play {
        name: String,
        how: Ring,
    },
    /// Dauerklang unter einem Schlüssel. `vol` = 0 blendet aus.
    Loop {
        key: String,
        name: String,
        vol: f32,
        fade: f32,
        how: Ring,
    },
    /// Etwas trifft auf eine Oberfläche, `force` 0..1
    Hit {
        what: String,
        surface: String,
        force: f32,
        how: Ring,
    },
    /// Stellung des Mischpults, `weight` 0..1
    Snapshot {
        name: String,
        weight: f32,
        fade: Option<f32>,
    },
    /// Wert des Spiels, dem Klänge folgen
    Value {
        name: String,
        value: f32,
    },
    Music(Tune),
    /// Sprachaufnahme, die vorige bricht ab
    Voice {
        file: std::path::PathBuf,
        pos: Option<Vec3>,
        vol: f32,
    },
    VoiceStop,
    /// Nahtlos in der nächsten Szene: Dauerklänge, die sie nicht bald selbst nennt, blenden aus.
    /// `ids`: alte und neue Nummer der Figuren, die mitkommen
    Pass {
        shift: Vec3,
        ids: Vec<(u32, u32)>,
    },
    /// Mit einem Schnitt in der nächsten Szene, sonst wie `Pass`. `loaded`: aus einem Spielstand
    Cut {
        loaded: bool,
    },
    StopAll {
        fade: f32,
    },
}
#[derive(Clone, Debug, Serialize)]
pub enum Tune {
    Play {
        name: String,
        fade: f32,
        part: Option<String>,
    },
    Part {
        name: String,
        at: Grid,
        fade: f32,
    },
    /// Spannung 0..1
    Level(f32),
    Sting(String),
    Stop {
        fade: f32,
    },
}

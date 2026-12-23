//! Aufträge an den Mischer und was er zurückgibt.
use super::{Feed, Speakers, Voice};
use crate::dsp::{Hall, Shape, Squeeze};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// So viele einzelne Echos kann ein Klang haben
pub const ECHOES: usize = 6;

/// Ein Echo: der Weg über eine Wand
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tap {
    /// Verspätung gegenüber dem direkten Schall in Abtastungen
    pub delay: f32,
    pub gain: f32,
    /// 1 = hell, gegen 0 immer dumpfer
    pub clear: f32,
    pub dir: Vec3,
}
/// Wie ein Klang gerade zu hören ist
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub gain: f32,
    pub pitch: f32,
    /// Tief, mittel, hoch
    pub bands: [f32; 3],
    /// Aus Sicht des Kopfes: x rechts, y oben, -z vorn
    pub dir: Vec3,
    /// 0 = ein Punkt, 1 = rundherum
    pub spread: f32,
    /// Was in den Raum geht: tief, mittel, hoch
    pub send: [f32; 3],
    /// Mit gemessenen Kopfhörerfiltern statt einfacher Verteilung
    pub fine: bool,
    pub taps: [Tap; ECHOES],
}
impl Params {
    /// Nur Zahlen? Eine, die keine ist, bliebe in Filtern und Hall für immer
    pub fn whole(&self) -> bool {
        let taps = self.taps.iter().map(|t| t.delay + t.gain + t.clear + t.dir.element_sum()).sum::<f32>();
        let bands = self.bands.iter().chain(&self.send).sum::<f32>();
        (self.gain + self.pitch + self.spread + self.dir.element_sum() + bands + taps).is_finite()
    }
}
impl Default for Params {
    fn default() -> Self {
        Self {
            gain: 1.0,
            pitch: 1.0,
            bands: [1.0; 3],
            dir: Vec3::NEG_Z,
            spread: 0.0,
            send: [0.0; 3],
            fine: true,
            taps: Default::default(),
        }
    }
}
/// Ein Filter im Mischpult
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct EqDesc {
    pub kind: Shape,
    pub hz: f32,
    #[serde(default)]
    pub db: f32,
    #[serde(default = "flat")]
    pub q: f32,
}
fn flat() -> f32 {
    0.707
}
/// Leiser werden, solange ein anderer Bus spielt
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuckDesc {
    pub by: usize,
    /// Um so viele dB
    pub amount: f32,
    /// Ab diesem Pegel des anderen, in dB
    pub over: f32,
    pub attack: f32,
    pub release: f32,
}
/// Ein Bus. 0 ist der Ausgang, 1 der Raumklang. Eltern stehen vor ihren Kindern.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BusDesc {
    pub name: String,
    pub parent: usize,
    pub gain: f32,
    pub eq: Vec<EqDesc>,
    pub squeeze: Option<Squeeze>,
    pub duck: Vec<DuckDesc>,
}
pub const MASTER: usize = 0;
pub const SPACE: usize = 1;

/// Was sich an einem Bus während des Spiels ändert
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BusSet {
    pub gain: f32,
    /// Alles darüber fehlt (Hz), ab 20000 offen
    pub cutoff: f32,
}
impl Default for BusSet {
    fn default() -> Self {
        Self { gain: 1.0, cutoff: 20000.0 }
    }
}
/// Zeitpunkt in der Musik
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Grid {
    Now,
    Beat,
    #[default]
    Bar,
    /// Wenn der Teil zu Ende ist
    End,
}
/// Spur eines Teils: hörbar, wenn die Spannung zwischen `fade` liegt
#[derive(Clone, Debug, PartialEq)]
pub struct LayerDesc {
    pub gain: f32,
    /// Beginnt, ist ganz da, beginnt zu gehen, ist weg
    pub fade: [f32; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct PartDesc {
    pub bars: u32,
    pub next: usize,
    pub layers: Vec<LayerDesc>,
}
/// Ein Musikstück aus Teilen
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreDesc {
    pub bpm: f64,
    pub beats: u32,
    pub gain: f32,
    pub parts: Vec<PartDesc>,
}
pub enum Tune {
    /// Neues Stück, das alte blendet in so vielen Sekunden aus
    Load(Box<ScoreDesc>, f32),
    /// Teil bereitlegen, eine Quelle je Spur
    Arm(usize, Vec<Feed>),
    /// Zu diesem Teil wechseln
    Go(usize, Grid, f32),
    /// Spannung 0..1
    Level(f32),
    /// Kurzes Motiv über das, was spielt
    Sting(Box<Feed>, Grid, f32),
    Stop(f32),
}
pub enum Msg {
    Start(Box<Voice>),
    Set(u32, Params),
    /// Werte eines erzeugten Klangs
    Shape(u32, [f32; 4]),
    /// Ausblenden in so vielen Sekunden
    Stop(u32, f32),
    Buses(Vec<BusDesc>),
    Bus(usize, BusSet),
    Space(SpaceSet),
    Music(Tune),
    /// Gesamtlautstärke und Zeit bis dahin
    Volume(f32, f32),
    /// Obergrenze der Spitzen (Faktor) und Ziel der Lautheit in LUFS
    Master(f32, Option<f32>),
    Speakers(Speakers),
}
/// Der Raum um den Hörer
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceSet {
    pub hall: Hall,
    /// Sofort umschalten: Schnitt oder Szenenwechsel
    pub cut: bool,
}
/// Vom Mischer zurück: Was dort freigegeben würde, hielte den Ton auf
pub enum Back {
    Done(Box<Voice>),
    /// Diesen Teil der Musik bitte wieder bereitlegen
    Used(usize),
    Feeds(Vec<Feed>),
    Feed(Box<Feed>),
    Score(Box<ScoreDesc>),
    Buses(Vec<BusDesc>),
}

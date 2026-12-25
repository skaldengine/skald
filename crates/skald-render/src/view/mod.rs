//! Was das Spiel dem Renderer für ein Bild übergibt.
mod air;
mod camera;
mod cards;
mod contact;
mod curve;
mod decal;
mod develop;
#[cfg(feature = "editor")]
mod edit;
mod effects;
mod env;
mod flat;
mod flat_air;
mod flat_spark;
mod flow;
mod instance;
mod plan;
mod room;
mod volumes;

pub use air::*;
pub use camera::Camera;
pub use cards::*;
pub use contact::{ContactDesc, ContactGpu};
pub use curve::{CURVE, curve};
pub use decal::{Decal, FOREVER, MAX_DECALS, MAX_ON_THING, Wipe};
pub use develop::{Glare, Grade, Lens, Meter, Probe, Regions, Tone};
#[cfg(feature = "editor")]
pub use edit::*;
pub use effects::*;
pub use env::Env;
pub use flat::*;
pub use flat_air::*;
pub use flat_spark::*;
pub use flow::*;
pub use instance::*;
pub use plan::*;
pub use room::Room;
pub use volumes::*;

use crate::{
    Crowd, Field, Growth, Lamp, Marks, MistGpu, RibbonVert, Rubber, Sheet, Stamp, Tide, Tread, UiFrame, UiItem,
    WaterSet,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, RwLock},
};

/// Alles, was ein Bild braucht. Das Spiel füllt es jeden Frame neu.
#[derive(Default)]
pub struct View {
    pub cam: Camera,
    pub env: Env,
    pub air: AirView,
    pub time: f32,
    pub dt: f32,
    pub instances: Vec<Instance>,
    pub fields: Vec<Arc<Field>>,
    /// Werte für Shader des Spiels, die ein Skript für ganze Materialien gesetzt hat
    pub shades: Arc<BTreeMap<String, crate::Shade>>,
    /// Und für Gewässer, nach ihrem Namen
    pub waters: Arc<BTreeMap<String, crate::Shade>>,
    /// Bewuchs einer Landschaft
    pub growth: Option<Growth>,
    /// Fernes, das geht
    pub crowd: Option<Crowd>,
    /// Schneeauflage für Felder ohne eigene
    pub snow_cover: f32,
    /// So viel echter Schnee liegt auf allen Feldern
    pub snow_least: f32,
    /// Anteil der Kopien, der auf schwachen Karten fehlt
    pub fewer: f32,
    pub lights: Vec<Lamp>,
    pub effects: EffectsView,
    pub volumes: Vec<VolumeView>,
    pub ribbons: Vec<RibbonVert>,
    /// Shader des Spiels, auf die Ecken der Bänder zeigen
    pub bands: Vec<crate::OwnLook>,
    /// Schritte des Spiels mit eigenem Speicher
    pub compute: Arc<Vec<crate::ComputeDesc>>,
    /// Zellen daraus, die ein Skript wissen will: welcher Schritt und die Nummer darin
    pub asked: Vec<[u32; 2]>,
    /// Und die über das ganze Bild, die gerade zu sehen sind
    pub screens: Vec<crate::ScreenView>,
    pub stamps: Vec<Stamp>,
    /// Alle früheren, für Boden, der neu in die Karte der Spuren kommt
    pub marks: Option<Arc<Mutex<Marks>>>,
    pub ui: Vec<UiItem>,
    /// Shader des Spiels, auf die Stücke der Art 8 zeigen
    pub ui_looks: Vec<crate::OwnLook>,
    pub frames: Vec<UiFrame>,
    pub sheets: Vec<Arc<Sheet>>,
    pub fires: Vec<FireView>,
    pub mists: Vec<MistGpu>,
    /// Innenräume, siehe [`Room`]
    pub rooms: Vec<Room>,
    /// Füße und Flügel, denen Pflanzen nachgeben. Die acht nächsten zählen
    pub treads: Vec<Tread>,
    /// Fest in der Welt, spätere liegen über früheren. Dieselbe Liste noch einmal kostet nichts
    pub decals: Arc<Vec<Decal>>,
    pub water: Arc<WaterSet>,
    /// Wasser, das steigt, fließt oder wogt. `None`, wenn alles stillsteht
    pub tide: Option<Tide>,
    /// Störungen der Wasseroberfläche in diesem Bild: x, z, Radius, Stärke
    pub drops: Vec<[f32; 4]>,
    /// Straßen und Farbkarten auf dem Boden
    pub plan: Option<Plan>,
    /// 0 = schwarz, 1 = normal
    pub fade: f32,
    /// Harter Schnitt: Zeitverlauf verwerfen
    pub cut: bool,
    pub debug: u32,
    #[cfg(feature = "editor")]
    pub edit: Option<EditView>,
    /// Diese Figur mit dem Hintergrund vergleichen. Das Ergebnis steht in `Renderer::contrast`
    pub probe: Option<Probe>,
    /// Hintergrund eines Menüs: 0 = scharf, 1 = Mattglas
    pub backdrop: f32,
    /// Reifenspuren einer Rennstrecke
    pub rubber: Option<Arc<RwLock<Rubber>>>,
    /// Wo sie nach dem Regen schon trocken gefahren ist
    pub drying: Option<Arc<crate::Drying>>,
    /// Wie der Boden der Landschaft aussieht, deren Kacheln in `instances` stehen
    pub land: Option<Arc<crate::LandLook>>,
    /// So schnell füllen sich Spuren im Boden wieder, in Metern je Sekunde
    pub trail_heal: f32,
    /// Bilder in einer 3D-Szene
    pub cards: Option<Box<Cards>>,
    /// Eine 2D-Szene: Dann zählt nur das hier, dazu Zeit, Oberfläche und Blende. Von den Schritten für 3D läuft keiner
    pub flat: Option<Box<FlatView>>,
    /// Dieses Bild ist ein Teil des Bildschirms
    pub part: Option<Part>,
}
/// Ein Bild auf einem geteilten Bildschirm
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Part {
    pub at: [u32; 2],
    pub size: [u32; 2],
    /// Größe des ganzen Bildschirms
    pub whole: [u32; 2],
    /// Es folgen noch andere Bilder desselben Augenblicks
    pub more: bool,
    /// Seitenverkehrt, wie in einem Spiegel
    pub flip: bool,
}

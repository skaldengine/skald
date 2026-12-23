//! Was das Spiel dem Renderer für ein Bild übergibt.
mod air;
mod camera;
mod contact;
mod curve;
mod develop;
#[cfg(feature = "editor")]
mod edit;
mod env;
mod instance;
mod room;

pub use air::*;
pub use camera::Camera;
pub use contact::{ContactDesc, ContactGpu};
pub use curve::{CURVE, curve};
pub use develop::{Glare, Grade, Lens, Meter, Probe, Regions, Tone};
#[cfg(feature = "editor")]
pub use edit::*;
pub use env::Env;
pub use instance::*;
pub use room::Room;

use crate::{Field, Lamp, MistGpu, Particle, RibbonVert, Sheet, Stamp, Tide, Tread, UiFrame, UiItem, WaterSet};
use std::sync::Arc;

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
    /// Schneeauflage für Felder ohne eigene
    pub snow_cover: f32,
    /// So viel echter Schnee liegt auf allen Feldern
    pub snow_least: f32,
    /// Anteil der Kopien, der auf schwachen Karten fehlt
    pub fewer: f32,
    pub lights: Vec<Lamp>,
    pub particles: Vec<Particle>,
    pub ribbons: Vec<RibbonVert>,
    pub stamps: Vec<Stamp>,
    pub ui: Vec<UiItem>,
    pub frames: Vec<UiFrame>,
    pub sheets: Vec<Arc<Sheet>>,
    /// Ort und Größe, dann Farbe und Hitze
    pub fires: Vec<[f32; 8]>,
    pub mists: Vec<MistGpu>,
    /// Innenräume, siehe [`Room`]
    pub rooms: Vec<Room>,
    /// Füße und Flügel, denen Pflanzen nachgeben. Die acht nächsten zählen
    pub treads: Vec<Tread>,
    pub water: Arc<WaterSet>,
    /// Wasser, das steigt, fließt oder wogt. `None`, wenn alles stillsteht
    pub tide: Option<Tide>,
    /// Störungen der Wasseroberfläche in diesem Bild: x, z, Radius, Stärke
    pub drops: Vec<[f32; 4]>,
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
    /// Wie der Boden der Landschaft aussieht, deren Kacheln in `instances` stehen
    pub land: Option<Arc<crate::LandLook>>,
    /// So schnell füllen sich Spuren im Boden wieder, in Metern je Sekunde
    pub trail_heal: f32,
}

//! Ein Ding im Bild: welches Netz, wo, und was daran anders ist als am Netz selbst.
use super::Decal;
use glam::{Mat4, Vec3};
use std::{collections::BTreeMap, sync::Arc};

pub const I_TERRAIN: u32 = 1;
pub const I_WIND: u32 = 4;
/// Hat Material, das der Fragment-Shader ausschneidet / alles daran kann Löcher bekommen. Setzt der Renderer selbst
pub(crate) const I_CUT: u32 = 8;
pub(crate) const I_HOLES: u32 = 16;
/// Leuchtet als Lampe, siehe `Shape::Mesh`: Sein Licht kommt nicht noch einmal über Abpraller
pub const I_LAMP: u32 = 32;
/// Etwas daran / alles daran lässt Licht durch. Darüber stehen ab Bit 8 die Arten, siehe `res/glass.rs`
pub(crate) const I_GLASS: u32 = 128;
pub(crate) const I_CLEAR: u32 = 64;
/// Ab diesem Bit: wie viele Aufkleber daran haften, fünf Stellen
pub(crate) const DECALS_AT: u32 = 16;
/// Kachel einer Landschaft, siehe `land/`. `tint` trägt dann, wann sie ihre Gestalt wechselt
pub(crate) const I_LAND: u32 = 1 << 24;
/// Nur Strahlen sehen es, Schatten und Spiegelbild bleiben: der eigene Körper in der Ich-Ansicht, ein weiterer Teil
/// eines großen Netzes, eine Figur außerhalb des Bildes
pub const I_UNSEEN: u32 = 1 << 25;
/// Gehört zum Auge, siehe `e:view`. Aus freien Ansichten verschwindet es. Nur für den Prozessor
pub const I_HELD: u32 = 1 << 26;
/// Hat Material mit einem Shader des Spiels / der verschiebt Ecken / der macht Löcher. Setzt der Renderer selbst
pub(crate) const I_OWN: u32 = 1 << 27;
pub(crate) const I_MOVED: u32 = 1 << 28;
pub(crate) const I_PIERCED: u32 = 1 << 29;
/// Mehr Dinge auf einmal zeichnet der Renderer nicht
pub const MAX_INST: u32 = 32768;

#[derive(Clone, Debug)]
pub struct Instance {
    /// Kennung des Dings in der Welt, 0 = keines
    pub id: u32,
    pub mesh: u32,
    pub xform: Mat4,
    pub prev: Mat4,
    pub skinned: Option<u32>,
    pub flags: u32,
    pub snow: f32,
    pub glow: f32,
    pub variation: f32,
    pub tint: [f32; 4],
    pub lod_bias: f32,
    /// 0 bis 1: in Flecken aufgelöst. Unter null: gleichmäßig durchscheinend, der Schatten mit
    pub dissolve: f32,
    /// Nässe einer Figur: ganzer Teil aus dem Wasser * 255, Bruchteil vom Regen; dazu die Höhe des Wassersaums
    pub wet: [f32; 2],
    /// Dreck: Farbe und wie viel, 0 bis 1
    pub dirt: [f32; 4],
    /// Im Raytracing sichtbar? Kleinkram kostet dort mehr, als man sieht.
    pub rt: bool,
    /// So fein ist sein Netz für Strahlen, 1 = wie nötig, kleiner = um so viel gröber
    pub rt_detail: f32,
    /// Figuren: Standort und Größe, für Sichtbarkeit und Detailgrad (die Ecken liegen schon in Weltkoordinaten)
    pub origin: Option<(Vec3, f32)>,
    /// Lange Körper ohne feste Haltung (Drachen, Schlangen): Punkte darauf. Der nächste zur Kamera bestimmt den
    /// Detailgrad
    pub body: Vec<Vec3>,
    /// Lichtkanäle, ein Bit je Kanal: Nur Lampen mit einem gemeinsamen Kanal beleuchten es
    pub channels: u16,
    /// Zahl vom Spiel für Schritte über das ganze Bild, 0 = keine, siehe `mark_at` in shaders/own_screen.slang
    pub mark: u8,
    /// Schrammen vorn, hinten, links, rechts mit je 6 Bit, darüber 8 Bit Dreck
    pub scars: u32,
    /// Andere Materialien für dieses eine Ding: Name im Netz → Name in materials.toml
    pub paint: Option<Arc<BTreeMap<String, String>>>,
    /// Werte für Shader des Spiels, nur an diesem Ding. Gleiche dürfen sich eine Liste teilen
    pub shade: Option<Arc<crate::Shade>>,
    /// Aufkleber, die mit dem Ding wandern
    pub decals: Option<Arc<Vec<Decal>>>,
}
impl Instance {
    pub fn new(mesh: u32, xform: Mat4) -> Self {
        Self {
            id: 0,
            mesh,
            xform,
            prev: xform,
            skinned: None,
            flags: 0,
            snow: 0.0,
            glow: 1.0,
            variation: 0.5,
            tint: [1.0, 1.0, 1.0, 0.0],
            lod_bias: 1.0,
            dissolve: 0.0,
            wet: [0.0; 2],
            dirt: [0.0; 4],
            rt: true,
            rt_detail: 1.0,
            origin: None,
            body: vec![],
            channels: 1,
            mark: 0,
            scars: 0,
            paint: None,
            shade: None,
            decals: None,
        }
    }
    /// Standort und Größe einer Figur, von `cam` aus gesehen
    pub(crate) fn spot(&self, cam: Vec3) -> Option<(Vec3, f32)> {
        let (p, s) = self.origin?;
        let near = |a: &Vec3, b: &Vec3| a.distance_squared(cam).total_cmp(&b.distance_squared(cam));
        Some((self.body.iter().copied().min_by(near).unwrap_or(p), s))
    }
}

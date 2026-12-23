//! Gerechneter Rauch und Brand, wie das Spiel ihn bestellt. Gezeichnet wird in `frame/volumes.rs`.
use glam::Vec3;

/// Eine Bilderfolge von Volumen auf der Karte
#[derive(Clone, Copy, Debug)]
pub struct VolumeTex {
    pub first: u32,
    pub frames: u32,
    /// Breite des Kastens im Verhältnis zur Höhe
    pub wide: f32,
}
/// Ein Volumen in diesem Bild
#[derive(Clone, Debug)]
pub struct VolumeView {
    pub file: String,
    /// Mitte des Bodens
    pub pos: Vec3,
    pub height: f32,
    /// Drehung um y, Bogenmaß
    pub yaw: f32,
    /// So weit neigt es sich je Meter Höhe, in x und z
    pub lean: [f32; 2],
    /// Stelle in der Folge, 0 bis 1
    pub part: f32,
    pub loops: bool,
    pub heat: f32,
    pub density: f32,
    pub color: [f32; 3],
    pub tint: [f32; 3],
}

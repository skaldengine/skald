//! Gerechneter Rauch und Brand, wie das Spiel ihn bestellt. Gezeichnet wird in `frame/volumes.rs`.
use glam::Vec3;

/// Eine Bilderfolge von Volumen auf der Karte
#[derive(Clone, Copy, Debug)]
pub struct VolumeTex {
    pub first: u32,
    pub frames: u32,
    /// Breite des Kastens im Verhältnis zur Höhe
    pub wide: f32,
    /// Kasten in Metern, vom Fuß der Flamme aus: Ecke und Größe
    pub lo: [f32; 3],
    pub size: [f32; 3],
    /// Bilder je Sekunde, und wie schnell das Heiße darin steigt, in m/s
    pub pace: f32,
    pub rise: f32,
    /// Gas und Hitze statt Hitze und Ruß: Es leuchtet nur, wo Gas auf Luft trifft
    pub gas: bool,
}
/// Eine Flamme in diesem Bild
#[derive(Clone, Debug)]
pub struct FireView {
    pub pos: Vec3,
    pub scale: f32,
    /// So hell brennt sie, 0 = gar nicht
    pub heat: f32,
    /// Breite und Höhe, beides mal `scale`
    pub stretch: [f32; 2],
    /// 1 = läuft oben spitz zu
    pub taper: f32,
    /// So weit neigt sie sich je Meter Höhe, in x und z
    pub lean: [f32; 2],
    pub tint: [f32; 3],
    /// Name in `Res::volumes`, leer = die der Engine
    pub volume: String,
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

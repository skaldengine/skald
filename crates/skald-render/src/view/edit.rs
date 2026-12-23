//! Was der Editor zusätzlich von einem Bild will: Umrisse, Raster und welches Ding unter einem Punkt liegt.
use std::collections::HashMap;

/// Umriss eines Dings, mehrere lassen sich verbinden
pub const MARK_SELECTED: u32 = 1;
pub const MARK_PRIMARY: u32 = 2;
pub const MARK_HOVER: u32 = 4;
pub const MARK_AGENT: u32 = 8;

#[derive(Clone, Default, Debug)]
pub struct EditView {
    /// Kennung des Dings → Umrisse
    pub marks: HashMap<u32, u32>,
    pub grid: Option<Grid>,
    pub pick: Option<Pick>,
}
/// Raster in einer Ebene quer zu einer Achse
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// 0 = x, 1 = y, 2 = z
    pub axis: u32,
    /// Lage der Ebene auf ihrer Achse
    pub at: f32,
    /// Feinster Abstand der Linien
    pub cell: f32,
    pub strength: f32,
}
/// Frage: Was ist in diesem Rechteck zu sehen?
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pick {
    /// Damit der Fragende seine Antwort wiedererkennt
    pub tag: u32,
    /// Ecken in Pixeln des fertigen Bildes. Der erste Punkt bekommt Ort und Normale
    pub from: [f32; 2],
    pub to: [f32; 2],
}
/// Antwort, zwei Bilder später
#[derive(Clone, Default, Debug)]
pub struct Picked {
    pub tag: u32,
    /// Ding unter dem ersten Punkt
    pub id: Option<u32>,
    /// Ort und Normale dort, `None` im Himmel
    pub at: Option<(glam::Vec3, glam::Vec3)>,
    /// Alles, wovon im Rechteck etwas zu sehen ist
    pub ids: Vec<u32>,
}

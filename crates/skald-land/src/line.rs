//! Eine benannte Linie des Landes: Straße, Zaun, Fluss.
use crate::{
    desc::{SplineDesc, SplineKind},
    land::SPREAD,
    way::Way,
};

#[derive(Clone, Debug)]
pub struct Line {
    pub name: String,
    pub kind: SplineKind,
    pub way: Way,
    pub widest: f32,
    /// Alles, was die Datei darüber sagt. Flüsse haben eine leere Beschreibung
    pub desc: SplineDesc,
    pub river: Option<River>,
    /// Strecken in Metern vom Anfang, auf denen sie über Wasser führt
    pub bridges: Vec<[f32; 2]>,
    /// Sie kommt sich selbst so nahe, dass sich ihre Böschungen treffen
    pub folds: bool,
}
/// Was ein Fluss mehr weiß als sein Lauf. Der Lauf liegt auf der Wasserfläche
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct River {
    pub depth: f32,
    pub valley: f32,
    /// Nummer der Ebene in der Datei
    pub layer: usize,
}
impl Line {
    pub fn new(name: &str, kind: SplineKind, way: Way, desc: SplineDesc) -> Self {
        let widest = way.widest();
        Self { name: name.into(), kind, way, widest, desc, river: None, bridges: vec![], folds: false }
    }
    /// Gehört sie zu diesem Namen oder dieser Art?
    pub fn is(&self, name: &str) -> bool {
        self.name == name || self.kind.word() == name
    }
    /// Nur ein Lauf, nach dem sich Ebenen und Regeln richten: am Ort selbst ist nichts zu sehen
    pub fn bare(&self) -> bool {
        let d = &self.desc;
        self.river.is_none()
            && self.kind == SplineKind::Line
            && d.shape() <= 0.0
            && d.paint.is_empty()
            && d.surface.is_empty()
            && d.profile.is_empty()
            && d.place.is_empty()
    }
    /// Bis hierher ab der Mitte verändert sie den Boden
    pub fn reach(&self) -> f32 {
        match self.river {
            Some(_) => self.widest * 0.5 + 6.0,
            None if self.desc.shape() > 0.0 => self.widest * 0.5 + self.desc.shoulder() + self.desc.blend * SPREAD,
            None => 0.0,
        }
    }
}

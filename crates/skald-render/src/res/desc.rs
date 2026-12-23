//! Materialien, wie sie in `materials.toml` stehen.
use super::{DecalDesc, GlassDesc, VeilDesc};
use serde::{Deserialize, Serialize};

/// Eine Materiallage, z. B. „gold“ aus `assets/materials.toml`.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    /// Name des Textursatzes
    pub set: String,
    /// Kantenlänge einer Kachel in Metern
    pub size: f32,
    pub tint: [f32; 3],
    pub rough: f32,
    pub metal: f32,
    pub bump: f32,
    /// Sichtbare Tiefe in Metern (nur bei UV und Boden)
    pub depth: f32,
    pub uv: bool,
    /// Feine Struktur aus der Nähe und Flecken aus der Ferne (nur ohne UV), 0 = aus
    pub detail: f32,
}
impl Default for LayerDesc {
    fn default() -> Self {
        Self {
            set: "rock".into(),
            size: 1.0,
            tint: [1.0; 3],
            rough: 1.0,
            metal: 1.0,
            bump: 1.0,
            depth: 0.0,
            uv: false,
            detail: 1.0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MaterialDesc {
    pub a: LayerDesc,
    /// Zweite Lage. Die Alpha-Maske der Ecken steuert, wo sie erscheint.
    pub b: Option<LayerDesc>,
    /// Nur Gelände: Fels, der von selbst an steilen Stellen erscheint
    pub c: Option<LayerDesc>,
    /// Härte des Übergangs zwischen den Lagen
    pub blend: f32,
    pub emissive: [f32; 3],
    /// 1 = Leuchten nur dort, wo die Textur-Maske es erlaubt, -1 = nach dem Zufallswert der Ecken
    pub glow_mask: f32,
    pub sss: f32,
    pub sparkle: f32,
    /// Wie gern Schnee liegen bleibt
    pub snow: f32,
    pub two_sided: bool,
    /// Blätter: `name_alpha.png` schneidet die Form aus, Licht scheint durch
    pub cutout: bool,
    /// Nadeln und immergrüne Blätter: färben sich im Herbst nicht
    pub evergreen: bool,
    pub cloth: bool,
    /// Haare: Glanz und Durchlicht laufen quer zur Strähne, lose Haare wehen im Wind. Strahlen treffen die Haut darunter
    pub fur: bool,
    /// Holz: Maserung läuft an jedem Balken entlang (Richtung trägt art/maserung.py ein)
    pub grain: bool,
    /// Schmutz, Wasserläufe und abgeriebene Kanten 0..1, ohne Angabe 0.6 auf allem, was nicht leuchtet
    pub wear: Option<f32>,
    /// Moos in Fugen und auf Absätzen, dazu Flechten, 0..1. Beim Gelände wächst es auf dem Fels
    pub moss: f32,
    /// Knitterfalten, ohne Angabe 1 auf Stoff
    pub folds: Option<f32>,
    /// Sonderform: "terrain", "runes", "gem", "ember", "mountain", "skin", "teeth", "eye", "hair" oder leer
    pub special: String,
    /// Durchsichtig mit Brechung. Ohne eigene Lage `a` ist die Oberfläche glatt
    pub glass: Option<GlassDesc>,
    /// Durchscheinend ohne Brechung
    pub veil: Option<VeilDesc>,
    /// Aufkleber: die Lage `a` liegt auf dem, was unter ihr ist
    pub decal: Option<DecalDesc>,
}
impl MaterialDesc {
    /// Lässt Licht durch und braucht keine Texturen
    pub fn bare(&self) -> bool {
        (self.glass.is_some() || self.veil.is_some()) && self.a == LayerDesc::default()
    }
}
impl Default for MaterialDesc {
    fn default() -> Self {
        Self {
            a: Default::default(),
            b: None,
            c: None,
            blend: 3.0,
            emissive: [0.0; 3],
            glow_mask: 0.0,
            sss: 0.0,
            sparkle: 0.0,
            snow: 1.0,
            two_sided: false,
            cutout: false,
            evergreen: false,
            cloth: false,
            fur: false,
            grain: false,
            wear: None,
            moss: 0.0,
            folds: None,
            special: String::new(),
            glass: None,
            veil: None,
            decal: None,
        }
    }
}

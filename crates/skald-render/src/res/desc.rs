//! Materialien, wie sie in `materials.toml` stehen.
use super::{BurnDesc, DecalDesc, FabricDesc, GlassDesc, GroomDesc, PaintDesc, SkinDesc, StackDesc, VeilDesc};
use crate::own::{Shade, Shelf, names};
use serde::{Deserialize, Serialize};

/// Eine Materiallage, z. B. „gold“ aus `assets/materials.toml`.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    /// Name des Textursatzes. Leer = keiner: eine glatte Fläche, nur aus `tint`, `rough` und `metal`
    pub set: String,
    /// Kantenlänge einer Kachel in Metern
    pub size: f32,
    pub tint: [f32; 3],
    pub rough: f32,
    pub metal: f32,
    pub bump: f32,
    /// Ab diesem Abstand in Metern ist `bump` verschwunden, 0 = nie
    pub bump_far: f32,
    /// Sichtbare Tiefe in Metern (nur bei UV und Boden)
    pub depth: f32,
    /// So weit steht die Fläche heraus, in Metern: echte Geometrie nahe der Kamera
    pub relief: f32,
    pub uv: bool,
    /// Feine Struktur aus der Nähe und Flecken aus der Ferne (nur ohne UV), 0 = aus
    pub detail: f32,
    /// Muster ohne sichtbare Wiederholung: 1 = Sechsecke, jedes gedreht und versetzt, 0 = nur versetzt, -1 = aus.
    /// Ohne Angabe 1 auf Gelände, sonst aus
    pub hex: Option<f32>,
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
            relief: 0.0,
            bump_far: 0.0,
            uv: false,
            detail: 1.0,
            hex: None,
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
    /// Trübe Scheibe: Anteil des Lichts, der von der anderen Seite zerstreut durchkommt, 0..1
    pub pane: f32,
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
    /// Weitere Lagen, von unten nach oben
    pub layers: Vec<StackDesc>,
    /// Wie verschieden Dinge aus diesem Material aussehen, 0 bis 1
    pub vary: f32,
    /// Wie sehr der Boden an ihm hochkriecht, siehe `[env.contact]`. Ohne Angabe 1 auf allem Festen
    pub contact: Option<f32>,
    /// Knitterfalten, ohne Angabe 1 auf Stoff
    pub folds: Option<f32>,
    /// Sonderform: "terrain", "runes", "gem", "ember", "mountain", "skin", "teeth", "eye", "hair", "road", "paint" oder
    /// leer
    pub special: String,
    /// Durchsichtig mit Brechung. Ohne eigene Lage `a` ist die Oberfläche glatt
    pub glass: Option<GlassDesc>,
    /// Durchscheinend ohne Brechung
    pub veil: Option<VeilDesc>,
    /// Aufkleber: die Lage `a` liegt auf dem, was unter ihr ist
    pub decal: Option<DecalDesc>,
    /// Autolack. `special = "paint"` ist dasselbe mit den Vorgaben
    pub paint: Option<PaintDesc>,
    /// Shader des Spiels: `shaders/<name>.slang` rechnet die Fläche aus, siehe docs/en/shaders.md
    pub shader: Option<String>,
    /// Seine Werte
    pub values: Shade,
    /// So weit darf er Ecken höchstens verschieben, in Metern
    pub reach: f32,
    /// Boden einer Landschaft, trägt die Engine ein: Ihn zeichnet ein eigener Schritt
    #[serde(skip)]
    pub ground: bool,
    /// Woraus Stoff besteht, schließt `cloth` ein
    pub fabric: Option<FabricDesc>,
    /// Fängt Feuer: Das rechnet die Welt, gezeichnet wird es wie jedes andere
    pub burns: Option<BurnDesc>,
    /// Haare und Fell, die auf der Fläche wachsen. Nur an Figuren
    pub groom: Option<GroomDesc>,
    /// Poren, Furchen und Schweiß, nur mit `special = "skin"`
    pub skin: Option<SkinDesc>,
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
            pane: 0.0,
            snow: 1.0,
            two_sided: false,
            cutout: false,
            evergreen: false,
            cloth: false,
            fur: false,
            grain: false,
            wear: None,
            moss: 0.0,
            layers: vec![],
            vary: 0.2,
            contact: None,
            folds: None,
            special: String::new(),
            glass: None,
            veil: None,
            decal: None,
            paint: None,
            shader: None,
            values: Default::default(),
            reach: 0.0,
            ground: false,
            fabric: None,
            burns: None,
            groom: None,
            skin: None,
        }
    }
}
impl MaterialDesc {
    /// Der Lack, gleich wie er bestellt ist
    pub fn painted(&self) -> Option<PaintDesc> {
        self.paint.clone().or_else(|| (self.special == "paint").then(Default::default))
    }
    /// Schimmert wie Stoff
    pub fn woven(&self) -> bool {
        self.cloth || self.fabric.is_some()
    }
    /// Braucht keine Texturen, weil keine genannt sind
    pub fn bare(&self) -> bool {
        let own = self.glass.is_some() || self.veil.is_some() || self.fabric.is_some() || self.painted().is_some();
        let shaded = self.shader.is_some() && self.decal.is_none();
        (own || shaded) && self.a == LayerDesc::default() || shaded && self.a.set.is_empty()
    }
    /// Rechnet ihn vielleicht der große Durchgang? Genau weiß es erst `rich.rs`, wenn die Texturen da sind
    pub(crate) fn may_be_rich(&self) -> bool {
        self.shader.is_none() && (self.wants_much() || self.bare() && self.glass.is_none() && self.veil.is_none())
    }
    /// Dasselbe für die große Fassung der Shader des Spiels
    pub(crate) fn may_be_own_rich(&self) -> bool {
        self.shader.is_some() && self.wants_much()
    }
    fn wants_much(&self) -> bool {
        let layers = [Some(&self.a), self.b.as_ref()].into_iter().flatten();
        let deep = self.special != "terrain" && layers.clone().any(|l| l.depth > 0.0 && !l.uv);
        let own = self.fabric.is_some() || self.painted().is_some() || self.groom.is_some() || self.skin.is_some();
        let clear = self.glass.is_some() || self.veil.is_some();
        !clear && (own || deep || !self.layers.is_empty())
    }
    /// Alle Lagen, gleich wo sie stehen. Glattes Glas, glatter Lack und Stoff aus bloßen Fäden haben keine
    pub fn every_layer(&self) -> impl Iterator<Item = &LayerDesc> {
        let a = Some(&self.a).filter(|_| !self.bare());
        let all = a.into_iter().chain(&self.b).chain(&self.c).chain(self.layers.iter().map(|l| &l.a));
        all.filter(|l| !l.set.is_empty())
    }
    /// Will eine Lage ohne Texturen auskommen?
    pub(super) fn any_smooth(&self) -> bool {
        let more = self.b.iter().chain(&self.c).chain(self.layers.iter().map(|l| &l.a));
        std::iter::once(&self.a).chain(more).any(|l| l.set.is_empty())
    }
    /// Nennen die Werte seines Shaders etwas beim Namen?
    pub fn has_names(&self) -> bool {
        names(&self.values).next().is_some()
    }
    /// Alle Textursätze, auch die in den Werten eines eigenen Shaders. Dort kann ein Name auch das Bild eines Schritts
    /// meinen, das weiß nur `shelf`
    pub fn every_set<'a>(&'a self, shelf: &'a Shelf) -> impl Iterator<Item = &'a String> {
        let own = self.shader.as_deref().map_or(vec![], |s| shelf.sets(s, &self.values));
        self.every_layer().map(|l| &l.set).chain(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relief_fades_with_distance_only_when_asked() {
        let of = |t: &str| serde_json::from_str::<LayerDesc>(t).unwrap();
        assert_eq!(of(r#"{"bump": 2}"#).bump_far, 0.0);
        assert_eq!(of(r#"{"bump_far": 45}"#).bump_far, 45.0);
    }
}

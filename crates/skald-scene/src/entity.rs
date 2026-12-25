//! `[[entity]]`: ein Ding in der Szene, seine Größe und sein Festkörper.
use super::{EffectRef, EmitterDesc, FireDesc, Hang, LightDesc, Origin};
use crate::{BoatDesc, LadderDesc, PlaneDesc, RopeDesc};
use glam::{EulerRot, Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_2d::{BodyDesc, SpriteDesc};
use std::{collections::BTreeMap, sync::Arc};

/// Größe: eine Zahl, zwei oder drei.
#[derive(Clone, Copy, Deserialize, Serialize, Debug)]
#[serde(untagged)]
pub enum Scale {
    One(f32),
    /// Breite und Höhe in 2D
    Flat([f32; 2]),
    Each([f32; 3]),
}
impl Scale {
    pub fn vec(self) -> Vec3 {
        match self {
            Scale::One(s) => Vec3::splat(s),
            Scale::Flat([x, y]) => Vec3::new(x, y, 1.0),
            Scale::Each(s) => s.into(),
        }
    }
}

/// Trockener Schlamm
pub const MUD: [f32; 3] = [0.20, 0.135, 0.08];

/// Festkörper: "box" (halbe Kanten), "capsule"/"cylinder" (Radius, halbe Höhe), "sphere" (Radius),
/// "mesh" (die Dreiecke des Modells), "hull" (seine konvexe Hülle), "none"
#[derive(Clone, Default, Deserialize, Serialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColliderDesc {
    pub shape: String,
    #[serde(default)]
    pub size: Vec<f32>,
    #[serde(default)]
    pub offset: Vec3,
    /// Woraus es ist: Klang und Staub beim Aufprall, siehe `impacts.toml`
    #[serde(default)]
    pub material: String,
    /// Eigene Schicht aus `[physics] layers`
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub friction: Option<f32>,
    /// 0 = bleibt liegen, 1 = springt gleich hoch zurück
    #[serde(default)]
    pub bounce: Option<f32>,
    /// Sehr schnell, z. B. ein Pfeil: fliegt trotzdem durch nichts hindurch
    #[serde(default)]
    pub fast: bool,
    /// Trägt und hält Figuren auf, auch wenn es leichter als 25 kg ist, etwa das Brett einer Brücke
    #[serde(default)]
    pub carries: bool,
    /// Anteil der Schwere: 0 = schwebt, −0.1 = steigt wie ein Ballon
    #[serde(default)]
    pub gravity: Option<f32>,
    /// So stark bremst die Luft den Flug und die Drehung, je s
    #[serde(default)]
    pub drag: Option<f32>,
    #[serde(default)]
    pub spin_drag: Option<f32>,
    /// Achsen der Welt, in denen es sich nicht bewegt: x, y, z, turn, turn_x, turn_y, turn_z
    #[serde(default)]
    pub lock: Vec<String>,
    /// Schwerpunkt in den Achsen des Dings. Tief unten: ein Stehaufmännchen
    #[serde(default)]
    pub center: Option<Vec3>,
    /// Feste Fläche, die läuft wie ein Förderband, m/s in den Achsen des Dings
    #[serde(default)]
    pub belt: Option<Vec3>,
}

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EntityDesc {
    pub name: String,
    pub model: String,
    /// Figur aus `characters/<name>.toml`
    pub character: Option<String>,
    /// Auto aus `cars/<name>.toml`
    pub car: Option<String>,
    /// In 2D genügen zwei Zahlen
    #[serde(deserialize_with = "skald_2d::de::point")]
    pub pos: Vec3,
    /// Drehung in Grad: um y (Blickrichtung), x (nicken), z (rollen). Eine Zahl allein: gegen den Uhrzeiger, für 2D
    #[serde(deserialize_with = "skald_2d::de::turn")]
    pub rot: [f32; 3],
    pub scale: Scale,
    /// true: pos.y zählt ab dem Boden
    pub ground: bool,
    /// Automatische Schneeauflage, -1 = Wert der Szene
    pub snow: f32,
    pub glow: f32,
    #[serde(deserialize_with = "skald_2d::de::color")]
    pub tint: [f32; 4],
    /// Dreck, 0 = sauber, 1 = verkrustet, und seine Farbe
    pub dirt: f32,
    pub dirt_color: [f32; 3],
    /// Andere Materialien nur für dieses Ding: `{ w_tunic = "tuch_rot" }`
    pub paint: BTreeMap<String, String>,
    /// Werte für den Shader des Spiels, nur für dieses Ding: `{ melt = 0.4 }`
    pub shade: skald_render::Shade,
    pub visible: bool,
    pub wind: bool,
    /// Wirft Schatten und erscheint in Spiegelungen. Für kleinen Kram abschalten
    pub rt: bool,
    /// So fein ist sein Netz für Strahlen, 1 = wie nötig, 0.05 = bis zu zwanzigmal gröber
    pub rt_detail: f32,
    /// Ab dieser Entfernung in Metern unsichtbar, 0 = nie
    pub far: f32,
    pub collider: Option<ColliderDesc>,
    /// Bewegliche Masse in kg, 0 = fest
    pub mass: f32,
    /// Steht fest und fällt mit so vielen kg, sobald es nichts mehr trägt, 0 = nie
    pub falls: f32,
    /// Darf zerbrechen, wenn sein Modell in `breakables.toml` steht
    pub breaks: bool,
    /// Schwimmt und lässt sich steuern, `collider` ist dann das Deck
    pub boat: Option<BoatDesc>,
    /// Fliegt: Flügel und Triebwerk für einen losen Körper oder ein Boot
    pub plane: Option<PlaneDesc>,
    pub tags: Vec<String>,
    pub light: Option<LightDesc>,
    /// Lichtkanäle 1 bis 8, auf die es hört
    pub channels: Vec<u8>,
    /// Zahl für Shader des Spiels über das ganze Bild: Umrisse, Farben je Seite. 0 = keine
    pub mark: u8,
    /// Feuer, das am Ding hängt, pos relativ zu ihm
    pub fire: Option<FireDesc>,
    /// Effekt aus `effects/`, der am Ding hängt
    pub effect: Option<EffectRef>,
    /// Zeile im Text, `None` für Dinge aus Skripten
    #[serde(skip)]
    pub origin: Option<Arc<Origin>>,
    #[serde(skip)]
    pub hang: Option<Box<Hang>>,
    #[serde(skip)]
    pub sound: Option<Box<EmitterDesc>>,
    /// true: Figuren klettern frei daran. false: sie halten sich nirgends daran fest
    pub climb: Option<bool>,
    pub ladder: Option<LadderDesc>,
    pub rope: Option<RopeDesc>,
    /// Bild in 2D: ein Name oder eine Tabelle
    #[serde(deserialize_with = "skald_2d::named")]
    pub sprite: Option<SpriteDesc>,
    /// Körper in 2D
    pub body: Option<BodyDesc>,
    /// Bauteile mit ihren Angaben, siehe lua/parts.luau: `parts.door = { move = [0, 3, 0] }`
    pub parts: serde_json::Map<String, serde_json::Value>,
    #[serde(skip_serializing_if = "serde_json::Map::is_empty")]
    pub components: serde_json::Map<String, serde_json::Value>,
    /// Für `world:spawn`: gehört zum Spielstand. Was in der Szene steht, merkt sich die Engine ohnehin
    pub save: bool,
}
impl Default for EntityDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            model: String::new(),
            breaks: true,
            character: None,
            car: None,
            pos: Vec3::ZERO,
            rot: [0.0; 3],
            scale: Scale::One(1.0),
            ground: false,
            snow: -1.0,
            glow: 0.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            dirt: 0.0,
            dirt_color: MUD,
            paint: BTreeMap::new(),
            shade: BTreeMap::new(),
            visible: true,
            wind: false,
            rt: true,
            rt_detail: 1.0,
            far: 0.0,
            collider: None,
            mass: 0.0,
            falls: 0.0,
            boat: None,
            plane: None,
            tags: vec![],
            light: None,
            channels: vec![1],
            mark: 0,
            fire: None,
            effect: None,
            origin: None,
            hang: None,
            sound: None,
            climb: None,
            ladder: None,
            rope: None,
            sprite: None,
            body: None,
            parts: Default::default(),
            components: Default::default(),
            save: false,
        }
    }
}
impl EntityDesc {
    pub fn quat(&self) -> Quat {
        quat_deg(self.rot)
    }
    /// Ein Name, den es nur einmal geben darf. Teile eines Prefabs, das selbst keinen Namen hat, dürfen sich
    /// wiederholen: Sonst ließe es sich nur einmal hinstellen.
    pub fn has_own_name(&self) -> bool {
        let part = self.origin.as_ref().is_some_and(|o| o.within.is_some());
        !self.name.is_empty() && (!part || self.name.contains('/'))
    }
}
pub fn quat_deg(r: [f32; 3]) -> Quat {
    Quat::from_euler(EulerRot::YXZ, r[0].to_radians(), r[1].to_radians(), r[2].to_radians())
}

//! Ein Ding in der Welt: Lage, Aussehen, Licht, Festkörper und woran es hängt.
use super::Char;
use crate::{
    phys::{BoatDesc, Flight},
    scene::{ColliderDesc, EffectAt, FireDesc, LightDesc, Origin},
    traverse::{Cord, LadderDesc},
};
use glam::{Mat4, Quat, Vec3};
use skald_render::{Decal, Shade};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone)]
pub struct Entity {
    pub id: u32,
    pub name: String,
    pub model: String,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
    pub prev: Mat4,
    /// War im letzten Bild zu sehen. Sonst sagt `prev` nur, wo es einmal stand, und das Bild verschmierte bis dorthin
    pub shown: bool,
    pub snow: f32,
    /// Nur Figuren: nass vom Regen, 0 bis 1
    pub wet: f32,
    pub glow: f32,
    pub tint: [f32; 4],
    pub dirt: f32,
    pub dirt_color: [f32; 3],
    pub paint: Option<Arc<BTreeMap<String, String>>>,
    /// Werte für Shader des Spiels, nur für dieses Ding
    pub shade: Option<Arc<Shade>>,
    pub variation: f32,
    pub dissolve: f32,
    pub visible: bool,
    pub wind: bool,
    pub rt: bool,
    pub rt_detail: f32,
    /// Nur Schatten und Spiegelbild sind zu sehen
    pub unseen: bool,
    /// Vor dem Auge statt in der Welt
    pub held: Option<super::Held>,
    /// Ab hier unsichtbar, 0 = nie
    pub far: f32,
    pub tags: Vec<String>,
    pub light: Option<LightDesc>,
    /// Lichtkanäle als Bits
    pub channels: u8,
    /// Zahl für Shader des Spiels über das ganze Bild, 0 = keine
    pub mark: u8,
    /// Schrammen und Dreck eines Autos, siehe `cars/scars.rs`
    pub scars: u32,
    pub fire: Option<FireDesc>,
    /// Effekt, mit dem es entstanden ist
    pub effect: Option<EffectAt>,
    /// Bild in einer 2D-Szene
    pub sprite: Option<Box<crate::flat::Sprite>>,
    /// Körper in einer 2D-Szene
    pub body2: Option<Box<crate::flat::Body2>>,
    pub char: Option<Box<Char>>,
    pub attach: Option<Attach>,
    pub body: Option<Body>,
    /// Aufkleber, die an ihm haften, Orte im ruhenden Modell
    pub decals: Arc<Vec<Decal>>,
    /// Darf zerbrechen, wenn sein Modell Bruchstücke hat
    pub breaks: bool,
    /// Masse in kg, mit der es fällt, wenn es nichts mehr trägt, 0 = es bleibt stehen
    pub falls: f32,
    pub boat: Option<Arc<BoatDesc>>,
    /// Flügel, Knüppel und Anzeigen eines Flugzeugs
    pub plane: Option<Box<Flight>>,
    /// Woher es kommt: Datei und Zeile. `None` für Bewuchs und alles, was ein Skript hinstellt
    pub origin: Option<Arc<Origin>>,
    /// Die wievielte Zeile eines `[[place]]`, ab 0
    pub row: Option<u32>,
    /// Darf hier geklettert werden? `None`: Kanten ja, freie Flächen nein
    pub climb: Option<bool>,
    pub ladder: Option<LadderDesc>,
    pub rope: Option<Box<Cord>>,
    /// Nass aus dem Wasser: 0..1 und bis zu welcher Höhe über den Füßen, Meter
    pub soak: [f32; 2],
    /// Bauteile aus der Szene, `None` ohne welche
    pub parts: Option<Arc<serde_json::Map<String, serde_json::Value>>>,
    pub components: Option<Arc<serde_json::Map<String, serde_json::Value>>>,
    /// Vom Skript erzeugt und trotzdem im Spielstand: Beschreibung und Anfang
    pub saved: Option<Arc<(crate::scene::EntityDesc, crate::save::Thing)>>,
}
/// Festkörper eines Dings: zieht mit ihm um und lässt sich aus- und wieder einschalten
#[derive(Clone)]
pub struct Body {
    pub desc: Arc<ColliderDesc>,
    pub mass: f32,
    pub on: bool,
    /// Lage und Größe, für die er gerade steht
    pub at: (Vec3, Quat, Vec3),
    /// Lage am Anfang des letzten Bildes. Wer auf ihm steht, fährt von dort aus mit
    pub rode: (Vec3, Quat),
}
#[derive(Clone, Debug)]
pub struct Attach {
    pub parent: u32,
    pub to: AttachTo,
    pub local: Mat4,
}
#[derive(Clone, Copy, Debug)]
pub enum AttachTo {
    Root,
    Hand(usize),
    Bone(usize),
}
impl Entity {
    #[inline]
    pub fn xform(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rot, self.pos)
    }
}

//! Eine Art Block: Aussehen, Gestalt und was ein Spiel über ihn wissen muss.
use serde::{Deserialize, Serialize};

/// Gestalt eines Blocks
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeDesc {
    /// Füllt seine Zelle
    #[default]
    Cube,
    /// Die untere Hälfte
    Slab,
    /// Zwei gekreuzte Blätter, für Gras und Blumen
    Cross,
    /// Ein dünner Stab in der Mitte, für Fackeln
    Post,
    /// Fließt und füllt, was tiefer liegt
    Liquid,
}
/// Licht, das ein Block gibt
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LightDesc {
    pub color: [f32; 3],
    pub power: f32,
    /// So viele Meter weit reicht es
    pub range: f32,
}
impl Default for LightDesc {
    fn default() -> Self {
        Self { color: [1.0, 0.72, 0.42], power: 3.0, range: 12.0 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BlockDesc {
    /// Name in `materials.toml`. Leer: wie der Block heißt
    pub material: String,
    /// Nur für oben und unten
    pub top: String,
    pub bottom: String,
    pub shape: ShapeDesc,
    /// Trägt und hält auf. Vorgabe: alles außer `cross`, `post` und `liquid`
    pub solid: Option<bool>,
    /// Man sieht hindurch, also bleiben die Seiten seiner Nachbarn sichtbar: Glas, Laub
    pub clear: bool,
    /// So viele Sekunden braucht die bloße Hand dafür. Unter null: Er lässt sich nicht abbauen
    pub hard: f32,
    /// Damit geht es schneller, das Skript entscheidet wie viel
    pub tool: String,
    /// Was man dafür bekommt. Leer: ihn selbst, "none": nichts
    pub drop: String,
    /// Fällt, wenn nichts darunter ist
    pub falls: bool,
    /// Braucht festen Boden unter sich, sonst bricht er ab
    pub stands: bool,
    pub light: Option<LightDesc>,
    /// Klang und Spuren von Schritten, ein Name aus `sounds.toml`
    pub sound: String,
    /// So steht er in Listen und Taschen. Leer: sein Name in dieser Datei
    pub title: String,
}
impl Default for BlockDesc {
    fn default() -> Self {
        Self {
            material: String::new(),
            top: String::new(),
            bottom: String::new(),
            shape: ShapeDesc::Cube,
            solid: None,
            clear: false,
            hard: 1.0,
            tool: String::new(),
            drop: String::new(),
            falls: false,
            stands: false,
            light: None,
            sound: "stone".into(),
            title: String::new(),
        }
    }
}

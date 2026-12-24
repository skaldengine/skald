//! Was in `effects/<name>.toml` stehen darf: der Effekt und seine Quellen von Teilchen. Der Rest liegt in `around.rs`.
use super::around::{FlowDesc, GlowDesc, LampsDesc, NoiseDesc, PushDesc, VolumeDesc};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_render::Shade;

/// Ein Effekt: mehrere Quellen, dazu Licht und Klang
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EffectDesc {
    /// Weiter weg von der Kamera entsteht nichts, Meter
    pub range: f32,
    /// So weit setzt er in Brand, was aus einem Stoff mit `burns` ist, Meter. 0 = gar nicht
    pub ignites: f32,
    pub emitter: Vec<EmitterDesc>,
    /// Gerechneter Rauch und Brand
    pub volume: Vec<VolumeDesc>,
    /// Feuer und Rauch, die in der Nähe wirklich strömen
    pub flow: Option<FlowDesc>,
    /// Druckwelle, die alles Leichte ringsum wegbläst
    pub push: Option<PushDesc>,
    pub light: Option<GlowDesc>,
    pub sound: Option<NoiseDesc>,
}
impl Default for EffectDesc {
    fn default() -> Self {
        Self {
            range: 60.0,
            ignites: 0.0,
            emitter: vec![],
            volume: vec![],
            flow: None,
            push: None,
            light: None,
            sound: None,
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LookName {
    #[default]
    Smoke,
    Glow,
    Chunk,
    Spark,
    Flame,
    Drop,
    Leaf,
    Mote,
    Flash,
    Star,
    Shard,
    Paper,
    Bubble,
    Ring,
    Shell,
    Coin,
    Arc,
    Rune,
    Crack,
    Stain,
    Vortex,
    Zap,
    Haze,
    Shock,
}
impl LookName {
    /// Liegt in der Ebene der Quelle, statt sich zur Kamera zu drehen, wie `lies` in shaders/effect_types.slang
    pub fn lies(self) -> bool {
        use LookName::*;
        matches!(self, Ring | Arc | Rune | Crack | Stain | Vortex)
    }
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    #[default]
    Box,
    Ball,
    Ring,
    /// Oberfläche des Dings, dem die Quelle folgt
    Surface,
}
/// Was beim Auftreffen auf Festes geschieht
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Hit {
    #[default]
    None,
    Slide,
    Bounce,
    Land,
    Die,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InWater {
    #[default]
    Ignore,
    Die,
    Float,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum When {
    #[default]
    Hit,
    End,
}

/// Was eine Quelle tut, solange `[flow]` ihres Effekts gerechnet wird
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum InFlow {
    /// Läuft weiter
    Keep,
    /// Setzt aus
    Hide,
    /// Beginnt erst über dem Kasten, dort, wo der gerechnete Rauch endet
    Above,
}

/// Eine Quelle von Teilchen einer Art
#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    pub look: LookName,
    /// Shader des Spiels, der sie zeichnet: `shaders/<name>.slang`. `look` sagt dann nur noch, wie sie im Raum stehen
    pub shader: String,
    /// Seine Werte
    pub values: Shade,
    /// Statt dessen fliegt dieses Modell. `size` ist dann sein Maßstab
    pub model: String,
    /// Teilchen je Sekunde und auf einmal beim Beginn
    pub rate: f32,
    pub burst: u32,
    /// Dazu so viele je Meter, den die Quelle zurücklegt
    pub per_metre: f32,
    /// Sekunden bis zum Beginn, und wie lange die Quelle läuft, 0 = bis man sie anhält
    pub delay: f32,
    pub duration: f32,
    pub at: Vec3,
    pub shape: Shape,
    /// Halbe Kanten des Ortes, an dem sie entstehen
    pub area: Vec3,
    pub vel: Vec3,
    /// Zufälliges Tempo in alle Richtungen, und von der Mitte weg
    pub spread: f32,
    pub outward: f32,
    /// Anteil des Tempos der Quelle, den sie mitnehmen
    pub inherit: f32,
    /// Von, bis
    pub life: [f32; 2],
    pub size: [f32; 2],
    /// Verlauf der Größe: [Anteil des Lebens, Faktor], …
    pub grow: Vec<[f32; 2]>,
    pub color: [f32; 4],
    /// Verlauf der Farbe, mal `color`: [Anteil des Lebens, r, g, b, a], …
    pub colors: Vec<[f32; 5]>,
    /// Bis zu sechs Farben, mal `color`: Jedes Teilchen bekommt eine davon
    pub palette: Vec<[f32; 3]>,
    /// Anteil des Lebens zum Ein- und Ausblenden
    pub fade: [f32; 2],
    pub gravity: f32,
    /// Wie schnell sie das Tempo der Luft annehmen, je Sekunde
    pub drag: f32,
    /// Anteil des Windes
    pub wind: f32,
    /// Wirbel: Tempo in m/s, Größe in Metern
    pub swirl: f32,
    pub swirl_size: f32,
    pub hit: Hit,
    pub bounce: f32,
    pub water: InWater,
    /// So viel Farbe kommt vom Boden darunter
    pub ground: f32,
    /// Licht der Umgebung, 0 = leuchtet nur selbst. Vorgabe je nach Aussehen
    pub lit: Option<f32>,
    /// Länge in Flugrichtung als Weg in dieser Zeit, Sekunden
    pub stretch: Option<f32>,
    /// Umdrehung in Grad je Sekunde
    pub spin: f32,
    /// So weit reicht der Bogen von `arc`, in Grad, negativ von links nach rechts
    pub sweep: f32,
    /// Anteil der Bewegung ihrer Quelle, den sie mitmachen, solange sie leben
    pub follow: f32,
    /// Beschleunigung zu einem Punkt der Quelle hin, m/s², negativ von ihm weg. `orbit`: um ihre y-Achse herum
    pub pull: f32,
    pub orbit: f32,
    pub pull_at: Vec3,
    /// So weit reicht beides, in Metern, 0 = überall
    pub pull_range: f32,
    /// Wer dort ankommt, vergeht
    pub sink: bool,
    /// Leuchtspur hinter jedem Teilchen: so viele Sekunden zurück, und wie breit im Verhältnis zu ihm
    pub trail: f32,
    pub trail_width: f32,
    /// Einige von ihnen werfen wirklich Licht
    pub light: Option<LampsDesc>,
    /// So weich läuft Rauch in Flächen hinein, Meter
    pub soft: f32,
    /// Effekt, der beim Aufprall oder am Ende entsteht
    pub child: String,
    pub child_on: When,
    /// Wird auf schwachen Karten nicht ausgedünnt
    pub always: bool,
    /// Vorgabe: Rauch und Flammen setzen aus, alles andere fliegt weiter
    pub in_flow: Option<InFlow>,
}
impl Default for EmitterDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            look: LookName::Smoke,
            shader: String::new(),
            values: Shade::new(),
            model: String::new(),
            rate: 0.0,
            burst: 0,
            per_metre: 0.0,
            delay: 0.0,
            duration: 0.0,
            at: Vec3::ZERO,
            shape: Shape::Box,
            area: Vec3::ZERO,
            vel: Vec3::ZERO,
            spread: 0.0,
            outward: 0.0,
            inherit: 0.0,
            life: [1.0, 2.0],
            size: [0.05, 0.1],
            grow: vec![],
            color: [1.0; 4],
            colors: vec![],
            palette: vec![],
            fade: [0.1, 0.5],
            gravity: 0.0,
            drag: 1.0,
            wind: 0.0,
            swirl: 0.0,
            swirl_size: 1.0,
            hit: Hit::None,
            bounce: 0.3,
            water: InWater::Ignore,
            ground: 0.0,
            lit: None,
            stretch: None,
            spin: 0.0,
            sweep: 170.0,
            follow: 0.0,
            pull: 0.0,
            orbit: 0.0,
            pull_at: Vec3::ZERO,
            pull_range: 0.0,
            sink: false,
            trail: 0.0,
            trail_width: 0.6,
            light: None,
            soft: 0.25,
            child: String::new(),
            child_on: When::Hit,
            always: false,
            in_flow: None,
        }
    }
}

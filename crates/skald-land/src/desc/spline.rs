//! `[[spline]]`: Straßen, Wege, Zäune, Mauern, Seile. Die Art gibt nur Vorgaben für die übrigen Schlüssel.
use super::rows::{Columns, parse};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SplineKind {
    #[default]
    Line,
    Road,
    Path,
    Fence,
    Wall,
    Cable,
    /// Legt der Fluss selbst an, siehe `[[layer]] kind = "river"`
    River,
}
impl SplineKind {
    /// So heißt sie in der Datei
    pub fn word(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Road => "road",
            Self::Path => "path",
            Self::Fence => "fence",
            Self::Wall => "wall",
            Self::Cable => "cable",
            Self::River => "river",
        }
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SplineDesc {
    pub name: String,
    pub kind: SplineKind,
    pub off: bool,
    pub rows: String,
    pub columns: String,
    /// Das Ende trifft den Anfang
    pub closed: bool,
    /// Zwischen den Punkten sucht sie sich ihren Weg selbst
    pub find: bool,
    pub width: Option<f32>,
    /// Ebener Boden daneben
    pub shoulder: Option<f32>,
    /// Auf dieser Strecke wird der Boden wieder, wie er war
    pub blend: f32,
    /// Wie sehr der Boden der Linie folgt
    pub shape: Option<f32>,
    /// Größte Steigung in Prozent
    pub grade: Option<f32>,
    /// Größte Neigung in Kurven, in Grad
    pub camber: f32,
    /// km/h, für die sie reicht. 0: allein nach der Enge der Kurve
    pub speed: f32,
    /// Die Mitte liegt höher, in Prozent
    pub crown: Option<f32>,
    pub lift: f32,
    /// Boden auf den Schultern
    pub paint: String,
    /// Material eines eigenen Bandes
    pub surface: String,
    pub tile: f32,
    pub kerb: Option<KerbDesc>,
    /// Querschnitt, der die Linie entlang gezogen wird
    pub profile: Vec<[f32; 2]>,
    pub material: String,
    /// Eine Mauer aus einzelnen Steinen, so lang etwa in Metern. 0 = ein glatter Körper
    #[serde(skip_serializing_if = "smooth")]
    pub stones: f32,
    /// Material der Brücken, leer = wie die Fläche
    pub bridge: String,
    pub sag: f32,
    /// Pflanzen bleiben so weit weg
    pub clear: f32,
    pub place: Vec<AlongDesc>,
}
/// Wer keine Steine will, dessen Prüfsumme bleibt, wie sie war
fn smooth(stones: &f32) -> bool {
    *stones <= 0.0
}
impl Default for SplineDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            kind: SplineKind::Line,
            off: false,
            rows: String::new(),
            columns: "x z width bank y".into(),
            closed: false,
            find: false,
            width: None,
            shoulder: None,
            blend: 12.0,
            shape: None,
            grade: None,
            camber: 0.0,
            speed: 0.0,
            crown: None,
            lift: 0.0,
            paint: String::new(),
            surface: String::new(),
            tile: 6.0,
            kerb: None,
            profile: vec![],
            material: String::new(),
            stones: 0.0,
            bridge: String::new(),
            sag: 0.0,
            clear: 1.0,
            place: vec![],
        }
    }
}
/// Randstein in engen Kurven
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct KerbDesc {
    pub width: f32,
    pub height: f32,
    pub material: String,
    /// Nur in Kurven, die enger sind
    pub radius: f32,
    pub inside: bool,
    pub outside: bool,
}
impl Default for KerbDesc {
    fn default() -> Self {
        Self { width: 0.8, height: 0.05, material: "kerb".into(), radius: 200.0, inside: true, outside: false }
    }
}
/// Dinge entlang der Linie
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AlongDesc {
    pub model: String,
    pub every: f32,
    /// Meter rechts der Mitte
    pub side: f32,
    pub turn: f32,
    /// Dem Gefälle folgen
    pub pitch: bool,
    pub from: f32,
    /// 0 = bis zum Ende, negativ = vom Ende gezählt
    pub to: f32,
    pub scale: f32,
    pub sink: f32,
    /// Zufällig versetzt und gedreht, 0 bis 1
    pub jitter: f32,
    /// "", "mesh" oder "box"
    pub collider: String,
    pub far: f32,
    pub wires: Option<WireDesc>,
}
/// Leitungen vom einen zum nächsten
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct WireDesc {
    /// Wo sie am Modell hängen, x y z
    pub at: Vec<[f32; 3]>,
    pub material: String,
    pub sag: f32,
    /// Dicke
    pub width: f32,
}
impl Default for WireDesc {
    fn default() -> Self {
        Self { at: vec![], material: String::new(), sag: 1.0, width: 0.02 }
    }
}
impl Default for AlongDesc {
    fn default() -> Self {
        Self {
            model: String::new(),
            every: 10.0,
            side: 0.0,
            turn: 0.0,
            pitch: true,
            from: 0.0,
            to: 0.0,
            scale: 1.0,
            sink: 0.0,
            jitter: 0.0,
            collider: String::new(),
            far: 0.0,
            wires: None,
        }
    }
}
/// Ein Punkt der Linie, wie er in der Datei steht
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knot {
    pub x: f32,
    pub z: f32,
    pub width: Option<f32>,
    pub bank: Option<f32>,
    pub y: Option<f32>,
}

impl SplineDesc {
    pub fn knots(&self) -> Result<Vec<Knot>> {
        let c = Columns { known: &["x", "z", "width", "bank", "y"], least: 2 };
        let at = || format!("[[spline]] '{}'", self.name);
        let k: Vec<Knot> = parse(&self.rows, &self.columns, &c)
            .with_context(at)?
            .iter()
            .map(|r| Knot { x: r[0].unwrap_or(0.0), z: r[1].unwrap_or(0.0), width: r[2], bank: r[3], y: r[4] })
            .collect();
        ensure!(k.len() >= 2, "{}: needs at least two rows", at());
        for (i, w) in k.windows(2).enumerate() {
            ensure!((w[0].x, w[0].z) != (w[1].x, w[1].z), "{}: rows {} and {} are the same point", at(), i + 1, i + 2);
        }
        Ok(k)
    }
    pub fn is_road(&self) -> bool {
        self.kind == SplineKind::Road
    }
    /// Fahrbar oder begehbar: Es gibt eine Fläche
    fn paved(&self) -> bool {
        matches!(self.kind, SplineKind::Road | SplineKind::Path)
    }
    pub fn width(&self) -> f32 {
        self.width.unwrap_or(match self.kind {
            SplineKind::Road => 6.0,
            SplineKind::Path => 1.6,
            _ => 0.0,
        })
    }
    pub fn shoulder(&self) -> f32 {
        self.shoulder.unwrap_or(match self.kind {
            SplineKind::Road => 1.5,
            SplineKind::Path => 0.4,
            _ => 0.0,
        })
    }
    pub fn shape(&self) -> f32 {
        self.shape.unwrap_or(if self.paved() { 1.0 } else { 0.0 })
    }
    /// Steigung als Anteil, unendlich = folgt dem Boden
    pub fn grade(&self) -> f32 {
        self.grade.map_or(
            match self.kind {
                SplineKind::Road => 0.10,
                SplineKind::Path => 0.25,
                _ => f32::INFINITY,
            },
            |g| g.max(0.0) / 100.0,
        )
    }
    pub fn crown(&self) -> f32 {
        self.crown.unwrap_or(if self.kind == SplineKind::Road { 2.0 } else { 0.0 }) / 100.0
    }
}

//! `[[compute]]`: Schritte eines Spiels mit eigenem Speicher, den alle seine Shader lesen können. `[[screen]]`: Schritte
//! über das ganze Bild.
use super::{Hook, OwnLook, PictureDesc, Shade, Shelf};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// So viele Zellen hat ein Schritt höchstens, und alle einer Szene zusammen. Ihre Nummern stehen als `f32` in der
/// Tabelle der Werte, das geht genau bis 2^24
const MOST: u64 = 1 << 21;
const TOTAL: u64 = 1 << 22;

/// Nach so vielen Zellen darf ein Skript gleichzeitig fragen
pub const MOST_ASKED: usize = 256;

/// So oft läuft ein Schritt über das Bild höchstens hintereinander
const TURNS: u32 = 32;
/// Millisekunden, mehr braucht kein ganzes Bild
const LONGEST: f32 = 100.0;

/// Was in einer Zelle stand, nach der jemand gefragt hat
#[derive(Clone, Debug, PartialEq)]
pub struct CellAnswer {
    /// Name des Schritts
    pub step: String,
    pub cell: u32,
    pub value: [f32; 4],
}
/// Hier legt der Renderer die neuesten Antworten ab. So muss niemand auf ihn warten, der sie abholt
pub type CellAnswers = Arc<Mutex<Vec<CellAnswer>>>;

/// Wo der Speicher eines Schritts liegt, nach Namen: jetzt und im letzten Bild
pub(crate) type Grids = HashMap<String, [[f32; 4]; 2]>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ComputeDesc {
    /// So heißt er in den Shadern: `Grid ripples;`
    pub name: String,
    pub shader: String,
    /// Zellen in x, y und z. Was fehlt, ist 1
    pub size: Vec<u32>,
    /// Schritte je Sekunde
    pub rate: f32,
    /// Hinter dem Rand geht es auf der anderen Seite weiter
    pub wrap: bool,
    /// So viele Teilchen zeichnet er, jedes aus einer Spalte: `speck` in seinem Shader
    pub specks: u32,
    /// So viele Millisekunden darf er auf der Karte brauchen, sonst gibt es eine Warnung. 0 = egal
    pub limit: f32,
    pub values: Shade,
}
impl Default for ComputeDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            shader: String::new(),
            size: vec![256, 256],
            rate: 60.0,
            wrap: false,
            specks: 0,
            limit: 0.0,
            values: Shade::new(),
        }
    }
}
impl ComputeDesc {
    pub fn cells(&self) -> [u32; 3] {
        [0, 1, 2].map(|k| self.size.get(k).copied().unwrap_or(1))
    }
    fn count(&self) -> u64 {
        self.cells().iter().map(|n| u64::from(*n)).product()
    }
    fn check(&self) -> Result<()> {
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
        ensure!(
            self.name.starts_with(|c: char| c.is_ascii_alphabetic()) && self.name.chars().all(plain),
            "it needs a name of letters, digits and _, shaders read it as `Grid name;`"
        );
        ensure!(!self.shader.is_empty(), "'{}' needs a shader with a function `cell`", self.name);
        ensure!(
            (1..=3).contains(&self.size.len()) && self.size.iter().all(|n| (1..=65_536).contains(n)),
            "'{}': size is one to three numbers of cells, like [256, 256]",
            self.name
        );
        ensure!(self.count() <= MOST, "'{}': {} cells are too many, at most {MOST}", self.name, self.count());
        ensure!((1.0..=240.0).contains(&self.rate), "'{}': rate is 1 to 240 steps per second", self.name);
        ensure!((0.0..=LONGEST).contains(&self.limit), "'{}': limit is 0 to {LONGEST} milliseconds", self.name);
        ensure!(
            self.specks <= self.cells()[0],
            "'{}': {} specks need as many columns, write size = [{}, {}]",
            self.name,
            self.specks,
            self.specks,
            self.cells()[1]
        );
        Ok(())
    }
    /// Passt sein Shader zu ihm?
    pub fn fits(&self, shelf: &Shelf) -> Result<()> {
        shelf.fits(Hook::Cell, &self.shader, &self.values)?;
        if self.specks > 0 { shelf.fits(Hook::Speck, &self.shader, &self.values) } else { Ok(()) }
    }
    /// Alle Schritte einer Szene
    pub fn check_all(all: &[Self]) -> Result<()> {
        for (k, d) in all.iter().enumerate() {
            d.check()?;
            ensure!(all[..k].iter().all(|o| o.name != d.name), "two of them are called '{}'", d.name);
        }
        let sum: u64 = all.iter().map(Self::count).sum();
        ensure!(sum <= TOTAL, "all together have {sum} cells, that are too many, at most {TOTAL}");
        Ok(())
    }
}

/// Wo im Bild ein Schritt läuft
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenAt {
    /// An der Stelle der Beleuchtung der Engine, mit der Funktion `light`
    Light,
    /// Auf allem Festen, vor Wasser, Glas und Teilchen: Die liegen dann unverändert darüber
    Solid,
    /// Vor dem Hochrechnen, im Licht der Szene: Was hell ist, strahlt danach über
    Before,
    /// Zuletzt, in fertigen Farben und voller Größe
    #[default]
    After,
}
impl ScreenAt {
    /// Welche Funktion dort gefragt ist
    pub fn hook(self) -> Hook {
        if self == Self::Light { Hook::Light } else { Hook::Screen }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScreenDesc {
    /// So heißt er in Skripten. Ohne Namen: wie sein Shader
    pub name: String,
    pub shader: String,
    pub at: ScreenAt,
    /// Anteil am Bild, 0 = aus
    pub strength: f32,
    /// Schreibt mit `draw` in ein eigenes Bild statt auf den Schirm
    pub picture: Option<PictureDesc>,
    /// So oft hintereinander, jeder Durchgang liest den davor
    pub repeat: u32,
    /// Wie bei [`ComputeDesc::limit`]. Ein eigenes Bild wird dann kleiner
    pub limit: f32,
    pub values: Shade,
}
impl Default for ScreenDesc {
    fn default() -> Self {
        let (name, shader) = Default::default();
        let (at, values) = (ScreenAt::After, Shade::new());
        Self { name, shader, at, strength: 1.0, picture: None, repeat: 1, limit: 0.0, values }
    }
}
impl ScreenDesc {
    pub fn key(&self) -> &str {
        if self.name.is_empty() { &self.shader } else { &self.name }
    }
    /// Welche Funktion er braucht
    pub fn hook(&self) -> Hook {
        if self.picture.is_some() { Hook::Draw } else { self.at.hook() }
    }
    /// Alle einer Szene
    pub fn check_all(all: &[Self]) -> Result<()> {
        for (k, d) in all.iter().enumerate() {
            let (key, light) = (d.key(), d.at == ScreenAt::Light);
            let wants = match d.hook() {
                Hook::Draw => "draw",
                Hook::Light => "light",
                _ => "screen",
            };
            ensure!(!d.shader.is_empty(), "'{key}' needs a shader with a function `{wants}`");
            ensure!((0.0..=1.0).contains(&d.strength), "'{key}': strength is 0 to 1");
            ensure!((1..=TURNS).contains(&d.repeat), "'{key}': repeat is 1 to {TURNS} turns");
            ensure!((0.0..=LONGEST).contains(&d.limit), "'{key}': limit is 0 to {LONGEST} milliseconds");
            ensure!(
                !light || d.picture.is_none() && d.repeat == 1 && d.limit == 0.0,
                "'{key}': `picture`, `repeat` and `limit` do not go together with at = \"light\", the engine asks that \
                 function while it puts its own picture together. Write \"solid\", \"before\" or \"after\""
            );
            d.picture.map_or(Ok(()), |p| p.check(key))?;
            ensure!(all[..k].iter().all(|o| o.key() != key), "two of them are called '{key}', give each a name");
        }
        Ok(())
    }
}
/// Einer davon in diesem Bild. In der Liste stehen die mit [`ScreenAt::Light`] vorn
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenView {
    /// Siehe [`ScreenDesc::key`]
    pub name: String,
    pub look: OwnLook,
    pub strength: f32,
    pub at: ScreenAt,
    pub picture: Option<PictureDesc>,
    pub repeat: u32,
    pub limit: f32,
}
impl ScreenView {
    pub fn hook(&self) -> Hook {
        if self.picture.is_some() { Hook::Draw } else { self.at.hook() }
    }
}

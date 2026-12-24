//! Welche Materialien einen Shader des Spiels benutzen, und ob sie zu ihm passen.
use super::{OwnShader, Shade, Shelf, parse::DECAL};
use crate::MaterialDesc;
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

/// So weit darf ein Shader Ecken höchstens verschieben, in Metern. Mehr würde die Auswahl des Sichtbaren wertlos machen
const FAR: f32 = 20.0;

/// Ein Material mit eigenem Shader
#[derive(Clone, Debug)]
pub(crate) struct OwnMat {
    /// Nummer des Shaders auf der Karte
    pub nr: u32,
    pub reach: f32,
    pub holes: bool,
    /// Ein Schleier: Ihn zeichnet glass.slang, nicht der Schritt für Materialien
    pub veil: bool,
    /// Ein Boden einer Landschaft: Ihn zeichnet land.slang
    pub ground: bool,
    /// Ein Aufkleber: Ihn zeichnet, wer die Fläche darunter zeichnet
    pub sticker: bool,
    pub values: Shade,
}
/// Was an den Materialien eines Dings eigen ist
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Owned {
    pub any: bool,
    /// Auch ein Schleier
    pub veil: bool,
    pub reach: f32,
    pub holes: bool,
}
#[derive(Default)]
pub struct Stock {
    pub shelf: Arc<Shelf>,
    /// Zu jeder Nummer eines Materials
    mats: Vec<Option<OwnMat>>,
    /// Was seit neuen Shadern nicht mehr zusammenpasst
    pub(crate) wrong: Vec<String>,
}
impl Stock {
    pub(crate) fn of(&self, id: u32) -> Option<&OwnMat> {
        self.mats.get(id as usize)?.as_ref()
    }
    pub(crate) fn mats(&self) -> &[Option<OwnMat>] {
        &self.mats
    }
    pub(crate) fn set(&mut self, mats: Vec<Option<OwnMat>>) {
        self.wrong.clear();
        self.mats = if mats.iter().any(Option::is_some) { mats } else { vec![] };
    }
    /// Hat der Boden einer Landschaft einen eigenen Shader?
    pub(crate) fn grounds(&self) -> bool {
        self.mats.iter().flatten().any(|m| m.ground)
    }
    /// Hat ein Aufkleber einen eigenen Shader?
    pub(crate) fn stickers(&self) -> bool {
        self.mats.iter().flatten().any(|m| m.sticker)
    }
    /// Benutzt ein Material einen eigenen Shader?
    pub(crate) fn any(&self) -> bool {
        !self.mats.is_empty()
    }
    /// Andere Shader, dieselben Materialien. Was nicht mehr passt, gilt nicht, bis es jemand behebt: `wrong` sagt es
    pub(crate) fn renew(&mut self, shelf: Shelf, descs: &[(String, MaterialDesc)]) {
        self.shelf = Arc::new(shelf);
        let mut wrong = vec![];
        let mats = descs.iter().map(|(n, d)| {
            self.shelf.fit(n, d).unwrap_or_else(|e| {
                wrong.push(format!("{e:#}"));
                let (nr, s) = self.shelf.find(d.shader.as_deref()?).filter(|s| serves(s.1, d))?;
                if apart(s, d).is_some() {
                    return None;
                }
                let values = d.values.iter().filter(|(k, g)| s.value(k).and_then(|v| g.numbers(v.1)).is_ok());
                let values = values.map(|(k, g)| (k.clone(), g.clone())).collect();
                Some(OwnMat::new(nr, s, d, values))
            })
        });
        let mats = mats.collect();
        self.set(mats);
        self.wrong = wrong;
    }
}
impl OwnMat {
    fn new(nr: u32, s: &OwnShader, d: &MaterialDesc, values: Shade) -> Self {
        let sticker = d.decal.is_some();
        let reach = if s.does.moves && !sticker { d.reach.clamp(0.0, FAR) } else { 0.0 };
        Self { nr, reach, holes: s.does.holes && !sticker, veil: d.veil.is_some(), ground: d.ground, sticker, values }
    }
}
/// Hat der Shader die Funktion, die dieses Material braucht?
fn serves(s: &OwnShader, d: &MaterialDesc) -> bool {
    if d.decal.is_some() { s.does.decal } else { s.does.things() }
}
/// Was an diesem Material keinen Shader des Spiels verträgt, und was stattdessen geht. Diese Flächen rechnet die Engine
/// in einem anderen Schritt, oder ihre Kanäle bedeuten dort etwas anderes
fn apart(s: &OwnShader, d: &MaterialDesc) -> Option<String> {
    if d.decal.is_some() {
        let clear = d.glass.is_some() || d.veil.is_some();
        return clear.then(|| "a decal lies on other things and is no glass or veil itself. Remove one of them".into());
    }
    let flat = s.does.surface && !s.does.moves && !s.does.holes;
    let soil = d.ground || d.special == "terrain";
    let shape = s.does.moves || s.does.holes;
    Some(match d.special.as_str() {
        "skin" | "teeth" | "eye" | "hair" => format!(
            "special = \"{}\" has light of its own that a shader of the game cannot change. Remove `special`, then the \
             shader gets a plain surface",
            d.special
        ),
        "road" => {
            "a road mixes in the tracks of its cars after its layers. Remove `special`, or remove `shader`".into()
        }
        _ if d.painted().is_some() => {
            "paint has a clear coat that a shader of the game does not know. Remove `paint`, or remove `shader`".into()
        }
        _ if d.fur => {
            "fur keeps the direction of its hairs where a shader glows. Remove `fur`, or remove `shader`".into()
        }
        _ if d.groom.is_some() => {
            "the ground below its hairs belongs to the engine. Remove `groom`, or remove `shader`".into()
        }
        _ if d.glass.is_some() => {
            "glass bends the light in another step. Write `veil = {}` instead of `glass`, a veil takes a shader".into()
        }
        _ if d.veil.is_some() && !flat => {
            format!("on a veil a shader can only have `surface`, use s.opacity instead of `hole` in {}", s.label)
        }
        _ if d.veil.is_some() && s.does.plain => {
            format!("a veil is drawn with rays, and {} keeps out of them. Remove `#pragma rays plain` from it", s.label)
        }
        _ if soil && !flat => format!(
            "on the ground a shader can only have `surface`, because feet and wheels stand on its shape. Remove `move` \
             and `hole` from {}",
            s.label
        ),
        _ if shape && d.every_layer().any(|l| l.relief > 0.0) => {
            format!("relief does not go together with `move` or `hole` in {}. Remove relief", s.label)
        }
        _ => return None,
    })
}

impl Shelf {
    /// Alle Materialien gegen ihre Shader halten
    pub(crate) fn fit_all(&self, descs: &[(String, MaterialDesc)]) -> Result<Vec<Option<OwnMat>>> {
        descs.iter().map(|(n, d)| self.fit(n, d)).collect()
    }
    /// Dasselbe für `skald check`
    pub fn check(&self, descs: &[(String, MaterialDesc)]) -> Result<()> {
        self.fit_all(descs).map(drop)
    }
    fn fit(&self, name: &str, d: &MaterialDesc) -> Result<Option<OwnMat>> {
        let Some(shader) = &d.shader else {
            ensure!(
                d.values.is_empty() && d.reach == 0.0,
                "Material '{name}': `values` and `reach` belong to a shader of the game, add `shader = \"name\"`"
            );
            return Ok(None);
        };
        if self.is_broken(shader) {
            // Bis die Datei behoben ist, gilt die Fläche ohne ihn
            return Ok(None);
        }
        let (nr, s) = self.get(shader).with_context(|| format!("Material '{name}'"))?;
        let sticker = d.decal.is_some();
        ensure!(
            serves(s, d),
            "Material '{name}': {} needs a function `{}`",
            s.label,
            if sticker { DECAL } else { "void surface(inout Surface s, Point p, Values v)" }
        );
        s.check(&d.values).with_context(|| format!("Material '{name}', values"))?;
        if let Some(why) = apart(s, d) {
            anyhow::bail!("Material '{name}': {why}");
        }
        let moves = s.does.moves && !sticker;
        ensure!(
            !moves || d.reach > 0.0,
            "Material '{name}': {} moves points, so add `reach`, how far at most in metres, e.g. `reach = 0.2`",
            s.label
        );
        ensure!(moves || d.reach == 0.0, "Material '{name}': `reach` needs a function `move` in {}", s.label);
        ensure!(d.reach <= FAR, "Material '{name}': `reach` can be at most {FAR} metres");
        Ok(Some(OwnMat::new(nr, s, d, d.values.clone())))
    }
}

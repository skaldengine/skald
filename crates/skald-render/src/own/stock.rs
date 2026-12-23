//! Welche Materialien einen Shader des Spiels benutzen, und ob sie zu ihm passen.
use super::{OwnShader, Shade, Shelf};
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
                let (nr, s) = self.shelf.find(d.shader.as_deref()?).filter(|s| s.1.does.things())?;
                let values = d.values.iter().filter(|(k, g)| s.value(k).and_then(|v| g.numbers(v.1)).is_ok());
                let values = values.map(|(k, g)| (k.clone(), g.clone())).collect();
                Some(OwnMat { nr, reach: reach(s, d), holes: s.does.holes, veil: d.veil.is_some(), values })
            })
        });
        let mats = mats.collect();
        self.set(mats);
        self.wrong = wrong;
    }
}
fn reach(s: &OwnShader, d: &MaterialDesc) -> f32 {
    if s.does.moves { d.reach.clamp(0.0, FAR) } else { 0.0 }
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
        let (nr, s) = self.get(shader).with_context(|| format!("Material '{name}'"))?;
        ensure!(
            s.does.things(),
            "Material '{name}': {} needs a function `void surface(inout Surface s, Point p, Values v)`",
            s.label
        );
        s.check(&d.values).with_context(|| format!("Material '{name}', values"))?;
        let not = [
            (!["", "runes", "gem", "ember", "mountain"].contains(&d.special.as_str()), "this `special`"),
            (d.glass.is_some(), "glass"),
            (d.decal.is_some(), "decal"),
            (d.fur, "fur"),
        ];
        if let Some((_, what)) = not.iter().find(|n| n.0) {
            anyhow::bail!(
                "Material '{name}': a shader of the game does not go together with {what}. Remove one of them"
            );
        }
        ensure!(
            !s.does.moves || d.reach > 0.0,
            "Material '{name}': {} moves points, so add `reach`, how far at most in metres, e.g. `reach = 0.2`",
            s.label
        );
        ensure!(s.does.moves || d.reach == 0.0, "Material '{name}': `reach` needs a function `move` in {}", s.label);
        ensure!(d.reach <= FAR, "Material '{name}': `reach` can be at most {FAR} metres");
        ensure!(
            d.veil.is_none() || s.does.surface && !s.does.moves && !s.does.holes,
            "Material '{name}': on a veil a shader can only have `surface`, use s.opacity instead of `hole` in {}",
            s.label
        );
        let relief = d.every_layer().any(|l| l.relief > 0.0);
        ensure!(
            !(relief && (s.does.moves || s.does.holes)),
            "Material '{name}': relief does not go together with `move` or `hole` in {}. Remove relief",
            s.label
        );
        Ok(Some(OwnMat {
            nr,
            reach: reach(s, d),
            holes: s.does.holes,
            veil: d.veil.is_some(),
            values: d.values.clone(),
        }))
    }
}

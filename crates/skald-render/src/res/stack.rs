//! Weitere Lagen eines Materials, bis zu acht übereinander: `[[name.layers]]` in `materials.toml`. Jede liegt dort, wo
//! ihre Bedingungen es sagen. Auf der Karte stehen sie als zusätzliche Zeilen in der Tabelle der Materialien, ein
//! Shader (material_stack.slang) rechnet alle, deshalb wird beim Ändern nichts übersetzt.
use super::LayerDesc;
use crate::gpu_types::{LayerGpu, MaterialGpu, StackGpu, TermGpu};
use anyhow::{Result, ensure};
use bytemuck::Zeroable;
use serde::{Deserialize, Serialize};

pub const MOST_LAYERS: usize = 8;
const MOST_TERMS: usize = 4;

/// Eine Lage: Texturen, wo sie liegt und wie hart ihr Rand ist
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct StackDesc {
    pub a: LayerDesc,
    /// Alle müssen zutreffen, leer = überall
    #[serde(rename = "where")]
    pub place: Vec<TermDesc>,
    pub blend: f32,
    pub amount: f32,
    /// Klarer Überzug: glättet und glänzt, 0 bis 1. Eis, Lack, Schleim
    pub coat: f32,
    /// Wie dick die Lage an ihrem Rand wirkt: Schatten auf dem, was darunter hervorsieht, 0 bis 1
    pub lip: f32,
    /// Weicher Schimmer im Streiflicht wie bei Stoff und Flaum
    pub cloth: bool,
}
impl Default for StackDesc {
    fn default() -> Self {
        Self { a: Default::default(), place: vec![], blend: 4.0, amount: 1.0, coat: 0.0, lip: 0.0, cloth: false }
    }
}
/// Eine Bedingung: bei `from` 0, bei `to` 1, dazwischen ein Übergang. `from` darf größer sein
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TermDesc {
    pub by: By,
    pub from: f32,
    pub to: f32,
    /// `noise`: Größe der Flecken in Metern. `edge`: wie rund eine Kante sein darf, 1 = 2 cm
    #[serde(default = "one")]
    pub size: f32,
}
fn one() -> f32 {
    1.0
}
/// Wonach sich eine Lage richtet. Die Nummern kennt der Shader
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum By {
    /// Meter über dem Boden, ohne `[env.contact]` über dem Ursprung des Modells
    Ground,
    /// Wohin die Fläche zeigt: 1 = nach oben, 0 = Wand, -1 = Decke
    Slope,
    /// Winkel und Fugen: 1 = tief drin
    Cavity,
    /// Kanten nach der Krümmung des Netzes
    Edge,
    Noise,
    Red,
    Green,
    Blue,
    Alpha,
    /// Freie Maske im Textursatz von `a`
    Picture,
    /// Relief der Lagen darunter: 0 = Fuge, 1 = Erhebung
    Relief,
    Wet,
    Snow,
    /// Fester Zufall je Ding: So sieht nicht jedes gleich aus
    Seed,
}

pub(super) fn check(name: &str, d: &[StackDesc]) -> Result<()> {
    ensure!(d.len() <= MOST_LAYERS, "Material '{name}': {} layers, at most {MOST_LAYERS} are possible", d.len());
    for (i, l) in d.iter().enumerate() {
        let n = i + 1;
        ensure!(
            l.place.len() <= MOST_TERMS,
            "Material '{name}': layer {n} has {} conditions in 'where', at most {MOST_TERMS} are possible",
            l.place.len()
        );
        for t in &l.place {
            ensure!(t.from != t.to, "Material '{name}': layer {n}: 'from' and 'to' of a condition must differ");
            ensure!(t.size > 0.0, "Material '{name}': layer {n}: 'size' of a condition must be above 0");
        }
    }
    Ok(())
}

/// Zeile der Tabelle für eine Lage
pub(super) fn row(d: &StackDesc, a: LayerGpu) -> MaterialGpu {
    let mut s = StackGpu { a, sharp: d.blend, amount: d.amount.clamp(0.0, 1.0), coat: d.coat, ..Zeroable::zeroed() };
    s.flags = d.a.uv as u32 | (d.cloth as u32) << 1;
    s.terms = d.place.len() as u32;
    s.lip = d.lip.clamp(0.0, 1.0);
    for (o, t) in s.term.iter_mut().zip(&d.place) {
        *o = TermGpu { by: t.by as u32, from: t.from, scale: 1.0 / (t.to - t.from), size: 1.0 / t.size };
    }
    let mut m = MaterialGpu::zeroed();
    bytemuck::bytes_of_mut(&mut m)[..size_of::<StackGpu>()].copy_from_slice(bytemuck::bytes_of(&s));
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layers_are_checked_and_packed() {
        let t = TermDesc { by: By::Ground, from: 0.5, to: 0.0, size: 1.0 };
        let mut d = StackDesc { place: vec![t], ..Default::default() };
        assert!(check("x", &[d.clone()]).is_ok());
        assert!(check("x", &vec![d.clone(); 9]).is_err());
        let r = row(&d, Zeroable::zeroed());
        let s: StackGpu = *bytemuck::from_bytes(&bytemuck::bytes_of(&r)[..size_of::<StackGpu>()]);
        assert_eq!((s.terms, s.term[0].from, s.term[0].scale), (1, 0.5, -2.0));
        d.place[0].to = 0.5;
        assert!(check("x", &[d]).is_err());
    }
}

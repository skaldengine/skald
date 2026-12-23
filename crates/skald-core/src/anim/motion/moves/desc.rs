//! Was in `moves/<name>.toml` stehen darf.
use super::{blend::BlendDesc, when::NumDesc};
use crate::anim::motion::matching::MatchDesc;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Desc {
    /// Erster Zustand
    pub start: String,
    /// Auswege aus jedem Zustand
    #[serde(default)]
    pub to: Vec<EdgeDesc>,
    #[serde(default)]
    pub r#match: BTreeMap<String, MatchDesc>,
    pub state: BTreeMap<String, StateDesc>,
    /// Liegen über jedem Zustand, nach ihren Namen geordnet
    #[serde(default)]
    pub layer: BTreeMap<String, LayerDesc>,
    /// Eigene Körperteile: Anteil je Knochen
    #[serde(default)]
    pub mask: BTreeMap<String, BTreeMap<String, f32>>,
    #[serde(default)]
    pub event: Vec<EventDesc>,
    /// Eigene Zahlen für Bedingungen und Mischräume, mit Anfangswert
    #[serde(default)]
    pub param: BTreeMap<String, f32>,
    #[serde(default)]
    pub body: BodyDesc,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct StateDesc {
    /// Genau eins davon
    pub r#match: Option<String>,
    pub blend: Option<BlendDesc>,
    pub motion: Option<String>,
    /// Die Grundhaltung der Figur, wie ohne Aufnahmen
    #[serde(default)]
    pub rest: bool,
    /// Animation über dem Oberkörper, während die Beine diesem Zustand folgen
    pub upper: Option<String>,
    #[serde(default = "full")]
    pub upper_weight: f32,
    /// So weit drehen sich Hüfte und Beine höchstens in Laufrichtung, Grad
    #[serde(default)]
    pub hips: f32,
    /// Zustände einer Gruppe übernehmen beim Wechsel den Schritt
    pub sync: Option<String>,
    #[serde(default)]
    pub to: Vec<EdgeDesc>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct EdgeDesc {
    pub state: String,
    pub when: String,
    #[serde(default = "fade")]
    pub fade: f32,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct LayerDesc {
    /// Genau eins davon
    pub motion: Option<String>,
    pub clip: Option<String>,
    pub blend: Option<BlendDesc>,
    #[serde(default = "all")]
    pub mask: String,
    /// Nur den Unterschied zum ersten Bild auftragen
    #[serde(default)]
    pub add: bool,
    #[serde(default = "one")]
    pub weight: NumDesc,
    pub when: Option<String>,
    #[serde(default = "soon")]
    pub fade: f32,
    /// Im Schritt der Beine statt nach der Uhr
    #[serde(default)]
    pub step: bool,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct EventDesc {
    pub motion: String,
    pub name: String,
    /// Genau eins davon: Sekunden, oder wenn dieser Fuß aufsetzt
    pub t: Option<f32>,
    pub foot: Option<String>,
}
/// Was mit jeder Haltung geschieht, woher sie auch kommt
#[derive(Clone, Copy, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BodyDesc {
    /// In Kurven, ins Anlaufen und gegen das Halten
    pub lean: f32,
    /// Bergauf und bergab
    pub slope: f32,
    /// Längere oder kürzere Schritte statt rutschender Füße
    pub stride: f32,
}
impl Default for BodyDesc {
    fn default() -> Self {
        Self { lean: 1.0, slope: 1.0, stride: 1.0 }
    }
}
fn full() -> f32 {
    1.0
}
fn fade() -> f32 {
    0.3
}
fn soon() -> f32 {
    0.2
}
fn all() -> String {
    "full".into()
}
fn one() -> NumDesc {
    NumDesc::Fixed(1.0)
}

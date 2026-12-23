//! Fehler suchen: jede Datei prüft ein Thema und meldet Befunde mit Ding, Zahl, Grenze und Abhilfe.
pub mod accept;
pub mod cross;
pub mod feet;
pub mod floor;
pub mod light;
pub mod noise;
pub mod plane;
pub mod reach;
pub mod sheet;
pub mod stand;
pub mod surface;
pub mod void;

use super::{name::label, space::Space, tell::r1};
use glam::Vec3;
use serde_json::{Value, json};
use skald_core::world::{Entity, World};
use std::collections::BTreeSet;

/// Alle Arten mit einem Satz dazu, in der Reihenfolge ihrer Schwere
pub const KINDS: [(&str, &str); 24] = [
    ("stuck", "a character stands inside something solid, or the camera is inside a thing"),
    ("unreachable", "no way on foot leads there from the hero"),
    ("no_floor", "visible ground that carries nobody"),
    ("no_collider", "characters walk through this thing"),
    ("hole", "the picture shows nothing where something should be, or the inside of a model"),
    ("gap", "2D: one tile is missing in the ground"),
    ("seam", "2D: tiles have holes where they meet"),
    ("off_grid", "2D: a picture whose points do not fit the pixels of the rest"),
    ("floats", "touches nothing that stands on the ground"),
    ("sunk", "is below the ground"),
    ("doubled", "the same model stands twice in the same place"),
    ("overlaps", "is stuck deep inside another thing"),
    ("z_fighting", "two surfaces lie in the same place and flicker"),
    ("slides", "feet move over the ground while they should stand on it"),
    ("flicker", "brightness jumps although nothing moves"),
    ("noise", "the picture does not come to rest"),
    ("too_dark", "nothing can be seen there"),
    ("too_bright", "burnt out to white"),
    ("no_contrast", "the hero blends into the background"),
    ("repeats", "the same texture tile shows again and again"),
    ("blurry", "the texture is too coarse for this distance"),
    ("density", "the texture is much coarser or finer than on the things around it"),
    ("outside", "2D: beyond the bounds of the camera"),
    ("buried", "completely inside something else, nobody ever sees it and it only costs memory"),
];

/// Was ein Ding hat und wie man es behebt
#[derive(Clone, Debug)]
pub struct Finding {
    pub kind: &'static str,
    /// Kennung, 0 = das Bild oder die Szene als Ganzes
    pub thing: u32,
    pub id: String,
    pub value: f32,
    pub limit: f32,
    pub text: String,
    pub fix: String,
    pub pos: Option<Vec3>,
    /// Stelle im Bild von `Scan::seen`: links, oben, rechts, unten
    pub rect: Option<[u32; 4]>,
}
impl Finding {
    pub fn new(kind: &'static str, e: &Entity, value: f32, limit: f32, text: String) -> Self {
        Self { thing: e.id, id: label(e), pos: Some(e.pos), ..Self::whole(kind, value, limit, text) }
    }
    /// Betrifft kein einzelnes Ding
    pub fn whole(kind: &'static str, value: f32, limit: f32, text: String) -> Self {
        debug_assert!(KINDS.iter().any(|k| k.0 == kind));
        let id = String::new();
        Self { kind, thing: 0, id, value, limit, text, fix: String::new(), pos: None, rect: None }
    }
    pub fn fix(self, fix: String) -> Self {
        Self { fix, ..self }
    }
    pub fn at(self, p: Vec3) -> Self {
        Self { pos: Some(p), ..self }
    }
    pub fn seen(self, rect: [u32; 4]) -> Self {
        Self { rect: Some(rect), ..self }
    }
    pub fn rank(&self) -> usize {
        KINDS.iter().position(|k| k.0 == self.kind).unwrap_or(KINDS.len())
    }
    pub fn json(&self) -> Value {
        let mut j = json!({
            "kind": self.kind, "value": r3(self.value), "limit": r3(self.limit), "what": self.text, "fix": self.fix,
        });
        if !self.id.is_empty() {
            j["id"] = self.id.as_str().into();
        }
        if let Some(p) = self.pos {
            j["pos"] = json!(p3(p));
        }
        j
    }
}
fn r3(v: f32) -> f64 {
    (v as f64 * 1000.0).round() / 1000.0
}
pub fn p3(p: Vec3) -> [f64; 3] {
    [r1(p.x), r1(p.y), r1(p.z)]
}

/// Die Welt, wie die Prüfungen sie sehen
#[derive(Clone, Copy)]
pub struct Ground<'a> {
    pub w: &'a World,
    pub space: &'a Space,
    /// Dinge, die im letzten Bild des Spiels nicht stillstanden
    pub moving: &'a BTreeSet<u32>,
}
impl Ground<'_> {
    pub fn soil(&self, p: Vec3) -> Option<f32> {
        self.space.soil(p)
    }
}

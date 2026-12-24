//! Prüft den Import an selbst gebauten Dateien.
mod animal;
mod broken;
mod clear;
mod colors;
mod directions;
mod figure;
mod glb;
mod materials;
mod morphs;
mod moving;
mod other;
mod ready;
mod scene;
mod stopped;
mod whole;

use super::{
    Opts,
    convert::{Cut, Import},
    source::Source,
};
use anyhow::Result;
use glam::Vec3;
pub use glb::Glb;
use serde_json::{Value, json};
use skald_read::gltf::Doc;
use std::path::Path;

pub fn opts() -> Opts {
    Opts {
        file: "test.glb".into(),
        name: None,
        scale: None,
        up: None,
        turn: None,
        scene: None,
        file_scene: None,
        rigid: false,
        masks: false,
        split: false,
        calm: false,
        motions: false,
        no_motions: false,
        library: None,
        bones: None,
        range: None,
        round: false,
        replace: false,
        watch: false,
        credit: None,
    }
}
fn load(b: &[u8], o: &Opts) -> Result<Import> {
    convert(&Doc::parse(b, Path::new("."))?, o, Cut::All)
}
fn convert(doc: &Doc, o: &Opts, cut: Cut) -> Result<Import> {
    Source::new(doc, "ding", o)?.convert(cut)
}
/// Quadrat in der xy-Ebene, schaut nach +z, Bild steht aufrecht
const QUAD: [f32; 12] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0];
const FRONT: [f32; 12] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
const UV: [f32; 8] = [0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
fn quad(g: &mut Glb, tangent: bool) -> Value {
    let mut a = json!({"POSITION": g.floats("VEC3", 3, &QUAD), "NORMAL": g.floats("VEC3", 3, &FRONT),
        "TEXCOORD_0": g.floats("VEC2", 2, &UV)});
    if tangent {
        a["TANGENT"] = g.floats("VEC4", 4, &[1.0, 0.0, 0.0, 1.0].repeat(4)).into();
    }
    json!({"attributes": a, "indices": g.bytes("SCALAR", 1, &[0, 1, 2, 0, 2, 3]), "material": 0})
}
fn near(a: Vec3, b: Vec3) -> bool {
    a.distance(b) < 2e-3
}

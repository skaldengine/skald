//! Eine Datei, aus der ein Modell oder viele werden: Knoten, Skelett, Drehung und Materialien gelten für alle.
use super::{
    Opts,
    looks::Looks,
    pose::Skins,
    skeleton::{Skeleton, known},
};
use anyhow::{Result, ensure};
use glam::{Mat4, Vec3};
use skald_read::gltf::{Doc, Node};
use std::collections::BTreeSet;

pub struct Source<'a> {
    pub doc: &'a Doc,
    pub o: &'a Opts,
    pub nodes: Vec<Node>,
    pub skins: Skins,
    pub rig: Skeleton,
    /// Größe aus `--scale`
    pub scale: f32,
    /// Von der Datei zu Skald
    pub base: Mat4,
    pub looks: Looks,
    /// Was für die ganze Datei gilt
    pub notes: BTreeSet<String>,
}
impl<'a> Source<'a> {
    pub fn new(doc: &'a Doc, name: &str, o: &'a Opts) -> Result<Self> {
        let nodes = doc.nodes();
        ensure!(nodes.iter().all(|n| n.global.is_finite()), "an object has an impossible position or size");
        let mut notes = doc.notes.clone();
        note_scenes(doc, &mut notes);
        let skins = Skins::read(doc, &nodes)?;
        let rig = if o.rigid {
            Skeleton::default()
        } else {
            let own = known(doc, &nodes, &skins.used, &o.own_bones()?)?;
            Skeleton::collect(&nodes, &skins.used, o.turn, &own, &mut notes)?
        };
        let mut turn = o.turn.unwrap_or(180.0);
        if o.turn.is_none() && rig.backwards(turn) {
            turn = 0.0;
        }
        turn = rig.beast.as_ref().map_or(turn, |b| b.turn);
        let base = Mat4::from_scale(Vec3::splat(o.scale)) * Mat4::from_rotation_y(turn.to_radians());
        let looks = Looks::new(doc, &nodes, name);
        Ok(Self { doc, o, nodes, skins, rig, scale: o.scale, base, looks, notes })
    }
}
fn note_scenes(doc: &Doc, notes: &mut BTreeSet<String>) {
    let (all, own) = (doc.scenes(), doc.scene());
    if all.len() > 1 {
        let rest: Vec<&str> = all.iter().enumerate().filter(|s| s.0 != own).map(|s| s.1.as_str()).collect();
        let own = all.get(own).map_or("none", String::as_str);
        notes.insert(format!("Scene '{own}' was taken. Choose another one with --scene: {}", rest.join(", ")));
    }
}

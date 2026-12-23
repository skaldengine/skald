//! Eine Datei, die als glTF im Speicher liegt, in Skald-Form bringen: Haut, Skelett, Netz, Materialien.
use super::{
    Opts,
    beast::Beast,
    naming::{Names, name_materials},
    part::{Scene, Shape},
    pose::Skins,
    skeleton::{Skeleton, known},
    swing::{self, Soft},
    textures::Set,
    vrm,
};
use anyhow::{Context, Result, bail, ensure};
use glam::{Mat4, Vec3};
use skald_asset::RawMesh;
use skald_read::gltf::{Doc, Node};
use std::collections::BTreeSet;

pub struct Import {
    pub mesh: RawMesh,
    /// Name und TOML-Zeilen
    pub materials: Vec<(String, String)>,
    pub sets: Vec<Set>,
    pub human: bool,
    pub beast: Option<Beast>,
    /// Ohne Skelett in der Datei, hat aber Formziele
    pub puppet: bool,
    /// Hat ausgeschnittene Blätter
    pub plants: bool,
    /// Größe aus `--scale`
    pub scale: f32,
    /// Von der Datei zu Skald
    pub base: Mat4,
    /// `[spring.…]` für lose Knochen eines Menschen
    pub springs: String,
    pub notes: BTreeSet<String>,
}

/// `only`: nur dieser Knoten, sonst die ganze Szene
pub fn convert(doc: &Doc, name: &str, o: &Opts, only: Option<usize>) -> Result<Import> {
    convert_with(doc, name, o, only, &mut Names::default())
}
/// `names`: was schon vergeben ist, wenn aus einer Datei mehrere Modelle werden
pub fn convert_with(doc: &Doc, name: &str, o: &Opts, only: Option<usize>, names: &mut Names) -> Result<Import> {
    let nodes = doc.nodes();
    ensure!(nodes.iter().all(|n| n.global.is_finite()), "an object has an impossible position or size");
    let mut notes = doc.notes.clone();
    note_scenes(doc, &mut notes);
    let skins = Skins::read(doc, &nodes)?;
    let mut rig = if o.rigid {
        Skeleton::default()
    } else {
        let own = known(doc, &nodes, &skins.used, &o.own_bones()?)?;
        Skeleton::collect(&nodes, &skins.used, o.turn, &own, &mut notes)?
    };
    let puppet = !o.rigid && only.is_none() && rig.joints.is_empty() && has_morphs(doc, &nodes);
    if puppet {
        rig = Skeleton::puppet();
    }
    let mut turn = o.turn.unwrap_or(180.0);
    if o.turn.is_none() && rig.backwards(turn) {
        turn = 0.0;
    }
    turn = rig.beast.as_ref().map_or(turn, |b| b.turn);
    let base = Mat4::from_scale(Vec3::splat(o.scale)) * Mat4::from_rotation_y(turn.to_radians());
    let scene = Scene {
        doc,
        nodes: &nodes,
        skins: &skins,
        bone: &rig.bone,
        rigged: !rig.joints.is_empty(),
        base,
        masks: o.masks,
    };
    let mut shape = Shape { mesh: RawMesh { tangents: true, ..Default::default() }, tint: vec![], notes };
    for (at, n) in nodes.iter().enumerate() {
        let Some(mesh) = n.mesh.filter(|_| only.is_none_or(|k| k == at)) else { continue };
        let mesh = doc.list("meshes").get(mesh).context("a mesh is missing in the file")?;
        for by in copies(doc, n, only.is_some(), &mut shape.notes)? {
            for p in mesh["primitives"].as_array().map_or(&[][..], |a| a) {
                scene.add(at, &by, mesh, p, &mut shape)?;
                ensure!(
                    shape.mesh.indices.len() < 3 * MOST && shape.mesh.vertices.len() < 3 * MOST,
                    "'{}' brings the model above {MOST} triangles. Import with --split and place the copies with \
                     [[place]]",
                    n.name
                );
            }
        }
    }
    let Shape { mut mesh, tint, mut notes } = shape;
    ensure!(!mesh.indices.is_empty(), "The file contains no triangles");
    if let Some(v) = mesh.vertices.iter().find(|v| v.pos.iter().any(|x| x.abs() > FAR)) {
        bail!("a point lies at {:?}, more than 1000 km away. If the unit is wrong, import with --scale", v.pos);
    }
    let lift = if rig.human || rig.beast.is_some() { stand(&mut mesh, &mut notes) } else { 0.0 };
    rig.settle(base, lift);
    mesh.bones = rig.bones();
    let by_bone = |(index, s): (usize, [f32; 2])| {
        let node = nodes.iter().position(|n| n.index == index)?;
        Some((*rig.bone.get(&node)?, s))
    };
    let soft: Soft = vrm::soft(doc).into_iter().filter_map(by_bone).collect();
    let springs = if rig.human { swing::text(&mesh.bones, &soft) } else { String::new() };
    let mut i = Import {
        mesh,
        materials: vec![],
        sets: vec![],
        human: rig.human,
        beast: rig.beast,
        puppet,
        plants: false,
        scale: o.scale,
        base,
        springs,
        notes,
    };
    name_materials(doc, name, &tint, names, &mut i)?;
    if i.mesh.bones.is_empty() && i.plants && !o.calm && !o.masks {
        sway(&mut i.mesh);
        i.notes.insert("The leaves sway in the wind. If these are none, import again with --calm".into());
    }
    Ok(i)
}
/// So viele Dreiecke darf ein Modell haben. Mehr entstehen nur aus Abzügen oder aus einer kaputten Datei
const MOST: usize = 20_000_000;

/// Weiter weg liegt in keinem Modell etwas, und das Aufbereiten nimmt es auch nicht
const FAR: f32 = 1e6;

/// Lagen, an denen das Netz eines Knotens steht. `alone`: nur das Netz selbst ist gefragt
fn copies(doc: &Doc, n: &Node, alone: bool, notes: &mut BTreeSet<String>) -> Result<Vec<Mat4>> {
    let Some(all) = doc.instances(n.index)? else { return Ok(vec![Mat4::IDENTITY]) };
    ensure!(all.iter().all(|m| m.is_finite()), "a copy of '{}' has an impossible position or size", n.name);
    if alone {
        notes.insert(format!("'{}' stands {} times in the file. Place it with [[place]]", n.name, all.len()));
        return Ok(vec![Mat4::IDENTITY]);
    }
    notes.insert(format!("{} copies of '{}' became part of the model", all.len(), n.name));
    Ok(all)
}
fn note_scenes(doc: &Doc, notes: &mut BTreeSet<String>) {
    let (all, own) = (doc.scenes(), doc.scene());
    if all.len() > 1 {
        let rest: Vec<&str> = all.iter().enumerate().filter(|s| s.0 != own).map(|s| s.1.as_str()).collect();
        let own = all.get(own).map_or("none", String::as_str);
        notes.insert(format!("Scene '{own}' was taken. Choose another one with --scene: {}", rest.join(", ")));
    }
}
fn has_morphs(doc: &Doc, nodes: &[Node]) -> bool {
    let parts = nodes.iter().filter_map(|n| doc.list("meshes").get(n.mesh?)).filter_map(|m| m["primitives"].as_array());
    parts.flatten().any(|p| p["targets"].as_array().is_some_and(|t| !t.is_empty()))
}
/// Füße auf den Boden, sonst schwebt oder versinkt die Figur. Rückgabe: so weit ging es nach oben.
fn stand(m: &mut RawMesh, notes: &mut BTreeSet<String>) -> f32 {
    let low = m.vertices.iter().map(|v| v.pos[1]).fold(f32::MAX, f32::min);
    if low.abs() <= 0.02 {
        return 0.0;
    }
    m.vertices.iter_mut().for_each(|v| v.pos[1] -= low);
    notes.insert(format!("Character moved by {:.2} m so that it stands on the ground", -low));
    -low
}
/// Pflanzen wiegen sich von selbst: Ausschlag wächst mit der Höhe
fn sway(m: &mut RawMesh) {
    let (lo, hi) = m.vertices.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.pos[1]), b.max(v.pos[1])));
    let h = (hi - lo).max(1e-3);
    for v in &mut m.vertices {
        let t = (v.pos[1] - lo) / h;
        v.color[3] = ((h * 0.07).min(0.16) * t.powf(1.6) * 255.0).round() as u8;
    }
}

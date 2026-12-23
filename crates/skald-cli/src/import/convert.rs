//! Eine glTF-Datei im Speicher in Skald-Form bringen: Haut, Skelett, Netz, Materialien.
use super::{
    Opts,
    beast::Beast,
    material::cut,
    naming::name_materials,
    part::{Scene, Shape},
    pose::Skins,
    skeleton::{Skeleton, known},
    textures::Set,
};
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Vec3};
use skald_asset::{
    RawMesh,
    gltf::{Doc, Node},
};
use std::collections::BTreeSet;

pub struct Import {
    pub mesh: RawMesh,
    /// Name und TOML-Zeilen
    pub materials: Vec<(String, String)>,
    pub sets: Vec<Set>,
    pub human: bool,
    pub beast: Option<Beast>,
    pub notes: BTreeSet<String>,
}

/// `only`: nur dieser Knoten, sonst die ganze Szene
pub fn convert(doc: &Doc, name: &str, o: &Opts, only: Option<usize>) -> Result<Import> {
    let nodes = doc.nodes();
    let mut notes = BTreeSet::new();
    let skins = Skins::read(doc, &nodes)?;
    let mut rig = if o.rigid {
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
    let scene = Scene { doc, nodes: &nodes, skins: &skins, bone: &rig.bone, base, masks: o.masks };
    let mut shape = Shape { mesh: RawMesh { tangents: true, ..Default::default() }, tint: vec![], notes };
    for (at, n) in nodes.iter().enumerate() {
        note_instancing(doc, n, &mut shape.notes);
        let Some(mesh) = n.mesh.filter(|_| only.is_none_or(|k| k == at)) else { continue };
        let mesh = doc.list("meshes").get(mesh).context("a mesh is missing in the file")?;
        for p in mesh["primitives"].as_array().map_or(&[][..], |a| a) {
            scene.add(at, mesh, p, &mut shape)?;
        }
    }
    let Shape { mut mesh, tint, mut notes } = shape;
    ensure!(!mesh.indices.is_empty(), "The file contains no triangles");
    let lift = if rig.human || rig.beast.is_some() { stand(&mut mesh, &mut notes) } else { 0.0 };
    rig.settle(base, lift);
    mesh.bones = rig.bones();
    if mesh.bones.is_empty() && doc.list("materials").iter().any(|m| cut(doc, m)) {
        sway(&mut mesh);
    }
    let mut i = Import { mesh, materials: vec![], sets: vec![], human: rig.human, beast: rig.beast, notes };
    name_materials(doc, name, &tint, &mut i)?;
    Ok(i)
}
fn note_instancing(doc: &Doc, n: &Node, notes: &mut BTreeSet<String>) {
    if !doc.list("nodes")[n.index]["extensions"]["EXT_mesh_gpu_instancing"].is_null() {
        notes.insert("Instancing (EXT_mesh_gpu_instancing) is ignored. Use [[scatter]] in the scene instead".into());
    }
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

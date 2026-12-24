//! Eine Datei, die als glTF im Speicher liegt, in Skald-Form bringen: Haut, Skelett, Netz, Materialien.
use super::{
    beast::Beast,
    part::{Scene, Shape},
    skeleton::Skeleton,
    source::Source,
    swing::{self, Soft},
    textures::Set,
    vrm,
};
use anyhow::{Context, Result, bail, ensure};
use glam::Mat4;
use skald_asset::RawMesh;
use skald_read::gltf::{Doc, Node, index};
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
    /// Seine Blätter wiegen sich, wenn sein Ding `wind = true` hat
    pub sways: bool,
    /// Leuchtet, wenn sein Ding `glow = 1` hat
    pub glows: bool,
    /// Von den Längen der Datei zu Metern
    pub scale: f32,
    /// `[spring.…]` für lose Knochen eines Menschen
    pub springs: String,
    /// `faces/<name>.toml`, wenn die Datei Ausdrücke mitbringt
    pub face: Option<String>,
    /// Von wem die Figur ist, wenn es in der Datei steht
    pub credit: Option<String>,
    pub notes: BTreeSet<String>,
}

/// Was von der Datei in das Modell kommt
#[derive(Clone, Copy)]
pub enum Cut {
    /// Alles, was man sieht, jedes an seinem Platz
    All,
    /// Was die Datei nur zum Dagegenstoßen hat
    Solid,
    /// Dieser Knoten, an seinem Platz
    One(usize),
    /// Das Netz dieses Knotens, hierhin statt an seinen Platz
    At(usize, Mat4),
}

impl Source<'_> {
    pub fn convert(&mut self, cut: Cut) -> Result<Import> {
        let (doc, o) = (self.doc, self.o);
        let mut rig = self.rig.clone();
        let puppet = matches!(cut, Cut::All) && !o.rigid && rig.joints.is_empty() && has_morphs(doc, &self.nodes);
        if puppet {
            rig = Skeleton::puppet();
        }
        let Shape { mut mesh, tint, mut notes } = self.gather(cut, &rig)?;
        notes.extend(self.notes.iter().cloned());
        let lift = if rig.human || rig.beast.is_some() { stand(&mut mesh, &mut notes) } else { 0.0 };
        rig.settle(self.base, lift);
        mesh.bones = rig.bones();
        let bone = |index: usize| {
            let node = self.nodes.iter().position(|n| n.index == index)?;
            rig.bone.get(&node).copied()
        };
        let soft: Soft = vrm::soft(doc).into_iter().filter_map(|(k, s)| Some((bone(k)?, s))).collect();
        let springs = if rig.human { swing::text(&mesh.bones, &soft) } else { String::new() };
        let named = |k: usize| Some(mesh.bones[bone(k)?].name.clone());
        let mut face = None;
        if let Some(f) = rig.human.then(|| vrm::face(doc, &mesh, named)).flatten() {
            notes.extend(f.notes);
            face = Some(f.text);
        }
        let mut credit = None;
        if let Some(vrm::Terms { by, limits }) = vrm::terms(doc) {
            notes.insert(format!("{by}. {limits}"));
            credit = Some(by);
        }
        let mut i = Import {
            mesh,
            materials: vec![],
            sets: vec![],
            human: rig.human,
            beast: rig.beast,
            puppet,
            plants: false,
            sways: false,
            glows: false,
            scale: self.scale,
            springs,
            face,
            credit,
            notes,
        };
        self.looks.apply(doc, &tint, &mut i)?;
        if i.mesh.bones.is_empty() && i.plants && !o.calm && !o.masks {
            sway(&mut i.mesh);
            i.sways = true;
            i.notes.insert("The leaves sway in the wind. If these are none, import again with --calm".into());
        }
        Ok(i)
    }
    /// Der Körper, den die Datei zum Dagegenstoßen mitbringt. Auch Unsichtbares braucht ein Material, `look`
    pub fn solid(&mut self, look: &str) -> Result<Option<RawMesh>> {
        if !self.nodes.iter().zip(&self.roles).any(|(n, r)| n.mesh.is_some() && r.solid()) {
            return Ok(None);
        }
        self.bare(Cut::Solid, look).map(Some)
    }
    /// Nur die Form, mit einem einzigen Material
    pub fn bare(&mut self, cut: Cut, look: &str) -> Result<RawMesh> {
        let mut m = self.gather(cut, &Skeleton::default())?.mesh;
        m.materials = vec![look.into()];
        m.tri_material = vec![0; m.indices.len() / 3];
        Ok(m)
    }
    /// Alle Netzteile, die dazugehören, in Skald-Lage
    fn gather(&mut self, cut: Cut, rig: &Skeleton) -> Result<Shape> {
        let scene = Scene {
            doc: self.doc,
            nodes: &self.nodes,
            skins: &self.skins,
            bone: &rig.bone,
            rigged: !rig.joints.is_empty(),
            base: self.base,
            fixed: if let Cut::At(_, m) = cut { Some(m) } else { None },
            masks: self.o.masks,
        };
        let mesh = RawMesh { tangents: true, ..Default::default() };
        let mut shape = Shape { mesh, tint: vec![], notes: BTreeSet::new() };
        let (range, alone) = match cut {
            Cut::All | Cut::Solid => (0..self.nodes.len(), false),
            Cut::One(k) | Cut::At(k, _) => (k..k + 1, true),
        };
        for at in range {
            let role = self.roles[at];
            if matches!(cut, Cut::All) && !role.seen() || matches!(cut, Cut::Solid) && !role.solid() {
                continue;
            }
            let n = &self.nodes[at];
            let Some(mesh) = n.mesh else { continue };
            let mesh = self.doc.list("meshes").get(mesh).context("a mesh is missing in the file")?;
            let all = match scene.fixed {
                Some(_) => vec![Mat4::IDENTITY],
                None => copies(self.doc, n, alone, &mut shape.notes)?,
            };
            for by in all {
                for p in mesh["primitives"].as_array().map_or(&[][..], |a| a) {
                    scene.add((at, &by), mesh, p, &mut self.looks.shade, &mut shape)?;
                    ensure!(
                        shape.mesh.indices.len() < 3 * MOST && shape.mesh.vertices.len() < 3 * MOST,
                        "'{}' brings the model above {MOST} triangles. Import with --split and place the copies with \
                         [[place]]",
                        n.name
                    );
                }
            }
        }
        ensure!(!shape.mesh.indices.is_empty(), "it contains no triangles");
        if let Some(v) = shape.mesh.vertices.iter().find(|v| v.pos.iter().any(|x| x.abs() > FAR)) {
            bail!("a point lies at {:?}, more than 1000 km away. If the unit is wrong, import with --scale", v.pos);
        }
        Ok(shape)
    }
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
/// Hat ein Knoten Dreiecke? Punkte und Linien kommen nicht mit
pub fn has_faces(doc: &Doc, n: &Node) -> bool {
    let mesh = n.mesh.and_then(|m| doc.list("meshes").get(m));
    let parts = mesh.and_then(|m| m["primitives"].as_array());
    parts.is_some_and(|p| p.iter().any(|p| index(&p["mode"]).is_none_or(|m| m > 3)))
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

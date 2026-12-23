//! Eine Datei, aus der ein Modell oder viele werden: Knoten, Skelett, Drehung und Materialien gelten für alle.
use super::{
    Opts,
    looks::Looks,
    pose::Skins,
    roles::{Role, roles},
    size,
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
    /// Wozu jeder Knoten da ist
    pub roles: Vec<Role>,
    pub skins: Skins,
    pub rig: Skeleton,
    /// Von den Längen der Datei zu Metern
    pub scale: f32,
    /// Von der Datei zu Skald
    pub base: Mat4,
    pub looks: Looks,
    /// Was für die ganze Datei gilt
    pub notes: BTreeSet<String>,
    /// Was der Import von sich aus gerichtet hat, Teile eines Satzes
    pub done: Vec<String>,
}
impl<'a> Source<'a> {
    pub fn new(doc: &'a Doc, name: &str, o: &'a Opts) -> Result<Self> {
        let mut nodes = doc.nodes();
        ensure!(nodes.iter().all(|n| n.global.is_finite()), "an object has an impossible position or size");
        let mut notes = doc.notes.clone();
        note_scenes(doc, &mut notes);
        let mut done = vec![];
        if o.up.as_deref() == Some("z") {
            size::upright(&mut nodes, 1.0);
        }
        let skins = Skins::read(doc, &nodes)?;
        // In einer Szene steht alles still, auch eine Figur
        let rig = if o.rigid || o.scene.is_some() {
            Skeleton::default()
        } else {
            let own = known(doc, &nodes, &skins.used, &o.own_bones()?)?;
            let rig = Skeleton::collect(&nodes, &skins.used, o.turn, &own, &mut notes)?;
            match size::lying(&rig.joints).filter(|_| rig.human && o.up.is_none()) {
                Some(up) => {
                    size::upright(&mut nodes, up);
                    done.push("stood up, the figure was lying on its side (--up y keeps it)".into());
                    Skeleton::collect(&nodes, &skins.used, o.turn, &own, &mut notes)?
                }
                None => rig,
            }
        };
        let mut turn = o.turn.unwrap_or(180.0);
        if o.turn.is_none() && rig.backwards(turn) {
            turn = 0.0;
        }
        turn = rig.beast.as_ref().map_or(turn, |b| b.turn);
        let human = Some(&rig.joints[..]).filter(|_| rig.human);
        let guess = || size::scale(doc, &nodes, o, human, &mut notes);
        let (scale, why) = o.scale.map_or_else(guess, |s| (s, String::new()));
        done.extend(Some(why).filter(|w| !w.is_empty()));
        let roles = roles(doc, &nodes);
        let coarse = nodes.iter().zip(&roles).filter(|(n, r)| n.mesh.is_some() && **r == Role::Coarse).count();
        if coarse > 0 {
            done.push(format!("left out {coarse} coarser versions, because Skald makes its own"));
        }
        let base = Mat4::from_scale(Vec3::splat(scale)) * Mat4::from_rotation_y(turn.to_radians());
        let looks = Looks::new(doc, &nodes, name);
        Ok(Self { doc, o, nodes, roles, skins, rig, scale, base, looks, notes, done })
    }
}
/// Ein Satz aus allem, was gerichtet wurde
pub fn sentence(done: &[String]) -> String {
    match done {
        [] => String::new(),
        [one] => format!("{one}."),
        [first @ .., last] => format!("{} and {last}.", first.join(", ")),
    }
}
fn note_scenes(doc: &Doc, notes: &mut BTreeSet<String>) {
    let (all, own) = (doc.scenes(), doc.scene());
    if all.len() > 1 {
        let rest: Vec<&str> = all.iter().enumerate().filter(|s| s.0 != own).map(|s| s.1.as_str()).collect();
        let own = all.get(own).map_or("none", String::as_str);
        notes.insert(format!("Scene '{own}' was taken. Choose another one with --file-scene: {}", rest.join(", ")));
    }
}

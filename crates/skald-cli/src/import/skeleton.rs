//! Gelenke der Datei einsammeln und zu Knochen in Skald-Lage machen.
use super::{
    beast::{Beast, beast},
    human::human,
    slug,
};
use anyhow::{Result, ensure};
use glam::{Mat4, Quat, Vec3};
use skald_asset::Bone;
use skald_read::gltf::{Node, place};
use std::collections::{BTreeSet, HashMap};

/// Gelenk der Datei, erst in deren Lage, nach `Skeleton::settle` in Skald-Lage
#[derive(Clone)]
pub struct Joint {
    pub name: String,
    pub parent: i32,
    pub pos: Vec3,
}
#[derive(Default)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
    /// Knoten → Knochen
    pub bone: HashMap<usize, usize>,
    pub human: bool,
    pub beast: Option<Beast>,
}
impl Skeleton {
    /// `used`: Knoten, die in einer Haut als Gelenk vorkommen. `turn`: gewünschte Drehung
    pub fn collect(
        nodes: &[Node],
        used: &BTreeSet<usize>,
        turn: Option<f32>,
        notes: &mut BTreeSet<String>,
    ) -> Result<Self> {
        let mut s = Self::default();
        if used.is_empty() {
            return Ok(s);
        }
        for n in used {
            let parent = above(nodes, used, *n).map_or(-1, |p| s.bone[&p] as i32);
            s.bone.insert(*n, s.joints.len());
            s.joints.push(Joint { name: nodes[*n].name.clone(), parent, pos: place(&nodes[*n].global) });
        }
        // Wer vier Füße am Boden hat, ist kein Mensch, auch wenn seine Knochen so heißen
        let animal = beast(&s.joints, turn);
        let four = animal.as_ref().is_some_and(|b| b.legs() >= 4);
        if let Some(new) = if four { None } else { human(&mut s.joints) } {
            s.human = true;
            s.bone.values_mut().for_each(|b| *b = new[*b]);
        } else {
            unique(&mut s.joints);
            s.beast = animal;
            notes.insert(match &s.beast {
                Some(b) => format!("The skeleton is an animal: {}. Change that in [beast] if it is wrong", b.roles()),
                None => "The skeleton is neither human nor an animal with legs: it only moves as a bone chain \
                         (`body` in characters/*.toml). For an object that does not move, use --static"
                    .into(),
            });
        }
        ensure!(
            s.joints.len() <= 256,
            "{} bones are too many, the limit is 256. --static imports the model without its skeleton",
            s.joints.len()
        );
        Ok(s)
    }
    /// Zwei Knochen für etwas, das keine hat und sich trotzdem verformt. Alles hängt starr am ersten
    pub fn puppet() -> Self {
        let bone = |k: i32| Joint { name: format!("body_{k}"), parent: k - 1, pos: Vec3::Y * k as f32 };
        Self { joints: vec![bone(0), bone(1)], ..Default::default() }
    }
    /// Schaut eine Figur nach der Drehung um `turn` Grad nach hinten? Links ist von vorne gesehen −x.
    pub fn backwards(&self, turn: f32) -> bool {
        let x = |n: &str| {
            let p = self.joints.iter().find(|j| j.name == n).unwrap().pos;
            (Mat4::from_rotation_y(turn.to_radians()) * p.extend(1.0)).x
        };
        self.human && x("arm_l") > x("arm_r")
    }
    /// Gelenke in Skald-Lage bringen, `lift`: so weit ging das Netz nach oben
    pub fn settle(&mut self, base: Mat4, lift: f32) {
        self.joints.iter_mut().for_each(|j| j.pos = base.transform_point3(j.pos) + Vec3::Y * lift);
    }
    pub fn bones(&self) -> Vec<Bone> {
        let j = &self.joints;
        j.iter()
            .map(|b| Bone {
                name: b.name.clone(),
                parent: b.parent,
                pos: b.pos - if b.parent >= 0 { j[b.parent as usize].pos } else { Vec3::ZERO },
                rot: Quat::IDENTITY,
            })
            .collect()
    }
}
/// Nächstes Gelenk über einem Knoten
fn above(nodes: &[Node], used: &BTreeSet<usize>, mut n: usize) -> Option<usize> {
    while let Some(p) = nodes[n].parent {
        if used.contains(&p) {
            return Some(p);
        }
        n = p;
    }
    None
}
/// Jedes Gelenk bekommt einen eigenen, brauchbaren Namen
pub(super) fn unique(joints: &mut [Joint]) {
    let mut seen = BTreeSet::new();
    for (i, j) in joints.iter_mut().enumerate() {
        j.name = Some(slug(&j.name)).filter(|n| !n.is_empty() && !seen.contains(n)).unwrap_or(format!("bone_{i}"));
        seen.insert(j.name.clone());
    }
}

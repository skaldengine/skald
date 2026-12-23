//! Gelenke der Datei einsammeln und zu Knochen in Skald-Lage machen.
use super::{
    beast::{Beast, beast},
    human::human,
    limbs, slug, vrm,
};
use anyhow::{Context, Result, bail, ensure};
use glam::{Mat4, Quat, Vec3};
use skald_asset::{Bone, motion::Skeleton as Common};
use skald_read::gltf::{Doc, Node, place};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Gelenk der Datei, erst in deren Lage, nach `Skeleton::settle` in Skald-Lage
#[derive(Clone)]
pub struct Joint {
    pub name: String,
    pub parent: i32,
    pub pos: Vec3,
}
#[derive(Clone, Default)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
    /// Knoten → Knochen
    pub bone: HashMap<usize, usize>,
    pub human: bool,
    pub beast: Option<Beast>,
}
impl Skeleton {
    /// `used`: Knoten, die in einer Haut als Gelenk vorkommen. `turn`: gewünschte Drehung. `own`: Knochen, die nicht am
    /// Namen erkannt werden sollen, als Stelle im gemeinsamen Skelett und Knoten
    pub fn collect(
        nodes: &[Node],
        used: &BTreeSet<usize>,
        turn: Option<f32>,
        own: &BTreeMap<usize, usize>,
        notes: &mut BTreeSet<String>,
    ) -> Result<Self> {
        let mut s = Self::default();
        if used.is_empty() {
            return Ok(s);
        }
        // Vor dem Benennen und Ordnen, das mit jedem Gelenk länger dauert
        few(used.len())?;
        for n in used {
            let parent = above(nodes, used, *n).map_or(-1, |p| s.bone[&p] as i32);
            s.bone.insert(*n, s.joints.len());
            s.joints.push(Joint { name: nodes[*n].name.clone(), parent, pos: place(&nodes[*n].global) });
        }
        // Wer vier Füße am Boden hat, ist kein Mensch, auch wenn seine Knochen so heißen
        let animal = beast(&s.joints, turn);
        let four = own.is_empty() && animal.as_ref().is_some_and(|b| b.legs() >= 4);
        let own: BTreeMap<usize, usize> = own.iter().filter_map(|(k, n)| Some((*k, *s.bone.get(n)?))).collect();
        if let Some(new) = if four { None } else { human(&mut s.joints, &own) } {
            s.human = true;
            s.bone.values_mut().for_each(|b| *b = new[*b]);
        } else {
            let names: Vec<String> = s.joints.iter().map(|j| j.name.clone()).collect();
            let lost = limbs::missing(&limbs::slots(&names));
            if !four && !lost.is_empty() {
                let lost: Vec<String> = lost.into_iter().map(|k| Common::human().names[k].clone()).collect();
                notes.insert(format!(
                    "If this is a human: {} not recognised. Name them in a TOML file, for example {} = \"{}\", and \
                     import again with --bones FILE. The bones are: {}",
                    if lost.len() == 1 { format!("{} was", lost[0]) } else { format!("{} were", lost.join(", ")) },
                    lost[0],
                    names[0],
                    names.join(", ")
                ));
            }
            if !own.is_empty() {
                bail!("the named bones do not make a human: hips, spine, arms and legs have to hang together");
            }
            unique(&mut s.joints);
            s.beast = animal;
            notes.insert(match &s.beast {
                Some(b) => format!("The skeleton is an animal: {}. Change that in [beast] if it is wrong", b.roles()),
                None => "The skeleton is neither human nor an animal with legs: it only moves as a bone chain \
                         (`body` in characters/*.toml). For an object that does not move, use --static"
                    .into(),
            });
        }
        few(s.joints.len())?;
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
fn few(bones: usize) -> Result<()> {
    ensure!(
        bones <= 256,
        "{bones} bones are too many, the limit is 256. --static imports the model without its skeleton"
    );
    Ok(())
}
/// Knochen, deren Rolle in der Datei steht (VRM) oder von Hand zugeordnet ist (`--bones`). Die Hand geht vor
pub fn known(
    doc: &Doc,
    nodes: &[Node],
    used: &BTreeSet<usize>,
    own: &BTreeMap<String, String>,
) -> Result<BTreeMap<usize, usize>> {
    let mut out = BTreeMap::new();
    for (slot, index, _) in vrm::bones(doc) {
        if let Some(n) = used.iter().find(|n| nodes[**n].index == index) {
            out.insert(slot, *n);
        }
    }
    let skel = Common::human();
    for (bone, name) in own {
        let slot = skel.find(bone).with_context(|| {
            format!("--bones: '{bone}' is not a bone of the common skeleton. Available: {}", skel.names.join(", "))
        })?;
        let node = used.iter().find(|n| nodes[**n].name == *name).with_context(|| {
            let all: Vec<&str> = used.iter().map(|n| nodes[*n].name.as_str()).collect();
            format!("--bones: the model has no bone '{name}'. Available: {}", all.join(", "))
        })?;
        out.insert(slot, *node);
    }
    Ok(out)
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
        let free = |n: &String| !n.is_empty() && !seen.contains(n);
        let numbered = || (i..).map(|k| format!("bone_{k}")).find(free);
        j.name = Some(slug(&j.name)).filter(free).or_else(numbered).unwrap_or_default();
        seen.insert(j.name.clone());
    }
}

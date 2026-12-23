//! Figuren aus Teilen: Bilder hängen an Knochen, Bewegungen drehen und schieben die Knochen. Alles in Punkten, y nach
//! oben, ab dem Fußpunkt. Steht die Figur still, liegt jeder Knochen wie im Text und ist nicht gedreht.
mod desc;
mod marks;
mod motion;
mod pose;
mod rig;
mod sheet;

pub use desc::{Bend, BoneDesc, Ease, MotionDesc, PartDesc, ReachDesc};
pub use marks::Marks;
pub use motion::Motion;
pub use pose::{Local, Place};
pub use rig::Rig;
pub(crate) use sheet::figure;

use crate::Clip;
use anyhow::{Context, Result, bail, ensure};
use glam::Vec2;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    /// Steht immer vor ihm in der Liste
    pub on: Option<usize>,
    pub at: Vec2,
    pub to: Vec2,
    pub loose: f32,
}
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub bone: usize,
    /// Zelle im Bogen
    pub cell: usize,
    /// Mitte des Bildes ab dem Anfang des Knochens, halbe Größe und Drehung im Bogenmaß
    pub mid: Vec2,
    pub half: Vec2,
    pub angle: f32,
    pub hidden: bool,
}
#[derive(Clone, Debug)]
pub struct Reach {
    pub name: String,
    pub bones: Vec<usize>,
    pub goal: Option<usize>,
    pub bend: Bend,
}
#[derive(Clone, Debug, Default)]
pub struct Puppet {
    pub bones: Vec<Bone>,
    /// Von hinten nach vorn
    pub parts: Vec<Part>,
    pub reaches: Vec<Reach>,
    /// In der Reihenfolge der Bewegungen des Bogens
    pub motions: Vec<Motion>,
}
/// Ein Teil, das schon weiß, wo es an der stehenden Figur liegt: eine Ebene aus Aseprite
#[derive(Clone, Debug)]
pub struct Piece {
    pub name: String,
    /// Ausschnitt im Bogen
    pub rect: [u32; 4],
    /// Linke obere Ecke im ganzen Bild
    pub at: [f32; 2],
    pub hidden: bool,
}
/// Was der Text einer Figur sagt
#[derive(Clone, Copy)]
pub struct Texts<'a> {
    pub bones: &'a BTreeMap<String, BoneDesc>,
    pub parts: &'a BTreeMap<String, PartDesc>,
    pub reaches: &'a BTreeMap<String, ReachDesc>,
    pub motions: &'a BTreeMap<String, MotionDesc>,
}

fn names<'a>(all: impl Iterator<Item = &'a String>) -> String {
    all.map(String::as_str).collect::<Vec<_>>().join(", ")
}
impl Puppet {
    /// Zurück kommen auch die Ausschnitte des Bogens und die Bewegungen zum Abspielen. `foot`: Fußpunkt im ganzen Bild
    pub fn build(t: Texts, pieces: &[Piece], foot: [f32; 2]) -> Result<(Self, Vec<[u32; 4]>, Vec<Clip>)> {
        let mut p = Self { bones: bones(t.bones)?, ..Default::default() };
        let bone = |n: &str| {
            let i = p.bones.iter().position(|b| b.name == n);
            i.with_context(|| format!("there is no bone '{n}', only {}", names(t.bones.keys())))
        };
        let mut all: Vec<(f32, Part, [u32; 4])> = vec![];
        let extra = pieces.iter().filter(|p| !t.parts.contains_key(&p.name)).map(|p| (&p.name, PartDesc::default()));
        for (n, d) in t.parts.iter().map(|(n, d)| (n, d.clone())).chain(extra) {
            let (order, part, rect) =
                part(n, &d, pieces, foot, &bone, &p.bones).with_context(|| format!("[part.{n}]"))?;
            all.push((order, part, rect));
        }
        ensure!(!all.is_empty(), "a figure with bones needs [part.name] tables, its pictures");
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut parts, mut cells) = (vec![], vec![]);
        for (i, (_, part, rect)) in all.into_iter().enumerate() {
            parts.push(Part { cell: i, ..part });
            cells.push(rect);
        }
        let of = |n: &str| {
            let i = parts.iter().position(|p: &Part| p.name == n);
            i.with_context(|| format!("there is no part '{n}', only {}", names(parts.iter().map(|p| &p.name))))
        };
        let mut reaches = vec![];
        for (n, d) in t.reaches {
            reaches.push(reach(n, d, &bone, &p.bones).with_context(|| format!("[reach.{n}]"))?);
        }
        let (mut motions, mut clips) = (vec![], vec![]);
        // Die darüberliegenden zuletzt, damit die erste eine ist, in der die Figur stehen kann
        let (still, name) = (MotionDesc { secs: 1.0, ..Default::default() }, "still".to_string());
        let (over, mut all): (Vec<_>, Vec<_>) = t.motions.iter().partition(|m| m.1.over);
        if all.is_empty() {
            all.push((&name, &still));
        }
        for (n, d) in all.into_iter().chain(over) {
            let at = || format!("[motion.{n}]");
            let next = d.next.as_ref().and_then(|n| t.motions.get(n));
            ensure!(next.is_none_or(|o| o.over == d.over), "[motion.{n}] next: only one of the two has over = true");
            motions.push(Motion::new(d, &bone, &of).with_context(at)?);
            clips.push(Motion::clip(n, d).with_context(at)?);
        }
        (p.parts, p.reaches, p.motions) = (parts, reaches, motions);
        Ok((p, cells, clips))
    }
    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }
    pub fn part(&self, name: &str) -> Option<usize> {
        self.parts.iter().position(|p| p.name == name)
    }
    /// Links, unten, rechts, oben der stehenden Figur
    pub fn bounds(&self) -> [f32; 4] {
        let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in self.parts.iter().filter(|p| !p.hidden) {
            let (mid, turn) = (self.bones[p.bone].at + p.mid, Vec2::from_angle(p.angle));
            let reach = turn.rotate(Vec2::X * p.half.x).abs() + turn.rotate(Vec2::Y * p.half.y).abs();
            let (a, b) = (mid - reach, mid + reach);
            r = [r[0].min(a.x), r[1].min(a.y), r[2].max(b.x), r[3].max(b.y)];
        }
        if r[0] > r[2] { [-0.5, 0.0, 0.5, 1.0] } else { r }
    }
}
/// Knochen so ordnen, dass jeder nach dem kommt, an dem er hängt
fn bones(all: &BTreeMap<String, BoneDesc>) -> Result<Vec<Bone>> {
    let mut out: Vec<Bone> = vec![];
    while out.len() < all.len() {
        let before = out.len();
        for (n, d) in all {
            if out.iter().any(|b| b.name == *n) {
                continue;
            }
            let on = out.iter().position(|b| b.name == d.on);
            if !d.on.is_empty() && on.is_none() {
                let known = all.contains_key(&d.on);
                ensure!(known, "[bone.{n}] on: there is no bone '{}', only {}", d.on, names(all.keys()));
                continue;
            }
            let first = all.values().find(|o| o.on == *n && o.at != d.at).map(|o| o.at);
            let to = Vec2::from(d.to.or(first).unwrap_or([d.at[0], d.at[1] + 1.0]));
            ensure!(to != Vec2::from(d.at), "[bone.{n}] at and to are the same point");
            ensure!((0.0..=1.0).contains(&d.loose), "[bone.{n}] loose goes from 0 to 1");
            out.push(Bone { name: n.clone(), on, at: d.at.into(), to, loose: d.loose });
        }
        if out.len() == before {
            let rest: Vec<&String> = all.keys().filter(|n| out.iter().all(|b| b.name != **n)).collect();
            bail!("these bones hang on each other in a circle: {}", names(rest.into_iter()));
        }
    }
    Ok(out)
}
type Find<'a> = &'a dyn Fn(&str) -> Result<usize>;
fn part(
    n: &str,
    d: &PartDesc,
    pieces: &[Piece],
    foot: [f32; 2],
    bone: Find,
    bones: &[Bone],
) -> Result<(f32, Part, [u32; 4])> {
    let own = match d.bone.as_str() {
        "" => bone(n).unwrap_or(0),
        b => bone(b)?,
    };
    let piece = pieces.iter().position(|p| p.name == n);
    let (rect, mid) = match (d.rect, piece.map(|i| &pieces[i])) {
        (Some(r), _) => {
            ensure!(pieces.is_empty(), "leave out rect, the parts are the layers of the file");
            let (w, h) = (r[2] as f32, r[3] as f32);
            let pin = d.pin.unwrap_or([w * 0.5, 0.0]);
            // Um den Anfang des Knochens drehen, dort steckt die Nadel
            let mid = Vec2::new(w * 0.5 - pin[0], pin[1] - h * 0.5);
            (r, Vec2::from_angle(d.angle.to_radians()).rotate(mid))
        }
        (None, Some(p)) => {
            ensure!(d.pin.is_none() && d.angle == 0.0, "pin and angle need rect, a layer of Aseprite lies where it is");
            let (w, h) = (p.rect[2] as f32, p.rect[3] as f32);
            let mid = Vec2::new(p.at[0] + w * 0.5 - foot[0], foot[1] - p.at[1] - h * 0.5);
            (p.rect, mid - bones[own].at)
        }
        (None, None) if !pieces.is_empty() => {
            bail!("the file has no layer with this name, only {}", names(pieces.iter().map(|p| &p.name)))
        }
        (None, None) => bail!("rect is missing: left, top, width and height of the part in the picture"),
    };
    ensure!(rect[2] > 0 && rect[3] > 0, "rect: the part has no size");
    let half = Vec2::new(rect[2] as f32, rect[3] as f32) * 0.5;
    let angle = d.angle.to_radians();
    let part = Part {
        name: n.into(),
        bone: own,
        cell: 0,
        mid,
        half,
        angle,
        hidden: d.hidden || piece.is_some_and(|i| pieces[i].hidden),
    };
    Ok((d.order.unwrap_or(piece.unwrap_or(0) as f32), part, rect))
}
fn reach(n: &str, d: &ReachDesc, bone: Find, bones: &[Bone]) -> Result<Reach> {
    let list = d.bones.iter().map(|b| bone(b)).collect::<Result<Vec<_>>>()?;
    ensure!(matches!(list.len(), 1 | 2), "bones are one or two, from the body outwards");
    ensure!(list.len() == 1 || bones[list[1]].on == Some(list[0]), "the second bone has to hang on the first");
    let goal = if d.goal.is_empty() { None } else { Some(bone(&d.goal)?) };
    let mut up = goal;
    while let Some(b) = up {
        ensure!(!list.contains(&b), "the goal must not hang on the bones that reach for it");
        up = bones[b].on;
    }
    Ok(Reach { name: n.into(), bones: list, goal, bend: d.bend })
}

#[cfg(test)]
mod tests;

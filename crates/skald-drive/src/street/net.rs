//! Das Netz: Spuren zwischen Kreuzungen und die Wege über sie. Beides sind Glieder (`Link`), die aufeinander folgen.
use super::{
    agent::NONE,
    cross::{Foe, foes},
    desc::{CrossDesc, Rule, TrafficDesc, UseDesc},
    lanes, meet,
    path::Path,
    turns,
};
use glam::{Vec2, Vec3, Vec3Swizzles};

/// Eine Straße, wie sie hereinkommt: die Mitte in Punkten alle paar Meter. Geschlossen: Der letzte ist der erste
#[derive(Clone, Debug, Default)]
pub struct Lay {
    pub name: String,
    pub points: Vec<Vec3>,
    pub closed: bool,
    pub width: f32,
    /// m/s
    pub speed: f32,
    /// Je Richtung
    pub lanes: u32,
    pub one_way: bool,
    pub priority: i32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkKind {
    /// Straße, Spur von der Mitte aus
    Lane { road: u32, index: u32 },
    /// Kreuzung, von welchem Arm zu welchem. Rechts −1, geradeaus 0, links 1, nach Verkehrsrichtung gespiegelt
    Turn { node: u32, from: u32, to: u32, way: i8 },
    /// Am Ende einer Straße zurück
    Back,
}
#[derive(Clone, Debug)]
pub struct Link {
    pub path: Path,
    pub kind: LinkKind,
    pub next: Vec<u32>,
    /// Breite der Spur
    pub width: f32,
    /// Spuren, die daneben entgegenkommen
    pub facing: Vec<u32>,
    /// An welcher Kreuzung und welchem Arm eine Spur endet, [`NONE`] = an keiner
    pub node: u32,
    pub arm: u32,
    /// Wege, die diesen hier kreuzen
    pub foes: Vec<Foe>,
    /// Hier führt es nicht weiter
    pub blind: bool,
}
impl Link {
    pub fn new(path: Path, kind: LinkKind, width: f32) -> Self {
        let (next, facing, foes) = (vec![], vec![], vec![]);
        Self { path, kind, next, width, facing, node: NONE, arm: NONE, foes, blind: false }
    }
    pub fn lane(&self) -> bool {
        matches!(self.kind, LinkKind::Lane { .. })
    }
}
/// Eine Straße, die in eine Kreuzung mündet
#[derive(Clone, Debug)]
pub struct Arm {
    pub road: u32,
    /// Von der Kreuzung weg
    pub dir: Vec2,
    /// Wo man wartet, am Rand der Straße, und wohin man dabei schaut
    pub stop: Vec3,
    pub look: Vec3,
    /// Größer hat Vorfahrt
    pub rank: f32,
    /// Mit wem zusammen er Grün hat
    pub phase: u32,
    pub into: Vec<u32>,
    pub out: Vec<u32>,
}
#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub pos: Vec3,
    pub radius: f32,
    pub rule: Rule,
    pub arms: Vec<Arm>,
    pub phases: u32,
    pub green: f32,
    pub yellow: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Net {
    pub roads: Vec<String>,
    pub links: Vec<Link>,
    pub nodes: Vec<Node>,
    /// Meter Spur zusammen
    pub length: f32,
    /// 1 = Rechtsverkehr, −1 = Linksverkehr
    pub hand: f32,
}
/// Eine Angabe zu einer Kreuzung gilt der nächsten in dieser Entfernung
const NEAR: f32 = 40.0;

impl Net {
    pub fn build(all: &[Lay], d: &TrafficDesc) -> anyhow::Result<Self> {
        let meets = meet::meets(all);
        let hand = if d.side == UseDesc::Right { 1.0 } else { -1.0 };
        let mut net = Self { roads: all.iter().map(|l| l.name.clone()).collect(), hand, ..Default::default() };
        for (k, m) in meets.iter().enumerate() {
            net.nodes.push(Node {
                name: format!("{}", k + 1),
                pos: m.pos,
                radius: m.radius,
                rule: Rule::Priority,
                arms: vec![],
                phases: 1,
                green: 14.0,
                yellow: 3.0,
            });
        }
        for j in &d.junction {
            net.tell(j)?;
        }
        for k in 0..all.len() {
            lanes::lay(&mut net, all, k, &meets);
        }
        for k in 0..net.nodes.len() {
            turns::cross(&mut net, k);
        }
        turns::ends(&mut net);
        for k in 0..net.nodes.len() {
            foes(&mut net, k);
        }
        net.length = net.links.iter().filter(|l| l.lane()).map(|l| l.path.len).sum();
        Ok(net)
    }
    fn tell(&mut self, j: &CrossDesc) -> anyhow::Result<()> {
        let at = Vec2::from_array(j.at);
        let far = |n: &Node| n.pos.xz().distance(at);
        let near = self.nodes.iter_mut().min_by(|a, b| far(a).total_cmp(&far(b)));
        let Some(n) = near.filter(|n| far(n) < NEAR + n.radius) else {
            anyhow::bail!("[[traffic.junction]] at = [{}, {}]: no junction is within {NEAR} m of it", at.x, at.y);
        };
        (n.rule, n.green, n.yellow) = (j.rule, j.green, j.yellow);
        if !j.name.is_empty() {
            n.name = j.name.clone();
        }
        Ok(())
    }
    /// Nächste Spur: Glied, Meter vom Anfang, Abstand. `dir`: In diese Richtung soll sie etwa führen
    pub fn nearest(&self, p: Vec3, dir: Option<Vec2>) -> Option<(u32, f32, f32)> {
        let lanes = self.links.iter().enumerate().filter(|(_, l)| l.lane());
        let found = lanes.filter_map(|(k, l)| {
            let (s, far) = l.path.nearest(p.xz());
            let (at, way) = l.path.at(s);
            let fits = dir.is_none_or(|d| d.dot(way.xz()) > 0.0) && (at.y - p.y).abs() < 8.0;
            fits.then_some((k as u32, s, far))
        });
        found.min_by(|a, b| a.2.total_cmp(&b.2))
    }
}

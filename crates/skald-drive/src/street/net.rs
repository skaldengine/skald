use super::{
    agent::NONE,
    cross::{Foe, foes},
    desc::{CrossDesc, Rule, TrafficDesc, UseDesc},
    lanes, meet,
    path::Path,
    turns,
};
use glam::{Vec2, Vec3, Vec3Swizzles};

#[derive(Clone, Debug, Default)]
pub struct Lay {
    pub name: String,
    pub points: Vec<Vec3>,
    pub closed: bool,
    pub width: f32,
    pub speed: f32,
    pub lanes: u32,
    pub one_way: bool,
    pub priority: i32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkKind {
    Lane { road: u32, index: u32 },
    Turn { node: u32, from: u32, to: u32, way: i8 },
    Back,
}
#[derive(Clone, Debug)]
pub struct Link {
    pub path: Path,
    pub kind: LinkKind,
    pub next: Vec<u32>,
    pub width: f32,
    pub facing: Vec<u32>,
    pub node: u32,
    pub arm: u32,
    pub foes: Vec<Foe>,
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
#[derive(Clone, Debug)]
pub struct Arm {
    pub road: u32,
    pub dir: Vec2,
    pub stop: Vec3,
    pub look: Vec3,
    pub rank: f32,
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
    pub length: f32,
    pub hand: f32,
}
const NEAR: f32 = 40.0;
const BESIDE: f32 = 2.6;
const ALONG: f32 = 0.9;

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
    pub(super) fn beneath(&self, p: Vec3, dir: Vec3, own: [u32; 2]) -> Option<(u32, f32)> {
        let dir = dir.xz().normalize_or_zero();
        let fits = |k: u32| {
            let path = &self.links.get(k as usize)?.path;
            let (s, far) = path.nearest(p.xz());
            let (at, way) = path.at(s);
            let along = way.xz().normalize_or_zero().dot(dir) >= ALONG;
            (along && far <= BESIDE && (at.y - p.y).abs() < 8.0).then_some((k, s, far))
        };
        let best = |lane: bool| {
            let all = (0..self.links.len() as u32).filter(|k| self.links[*k as usize].lane() == lane);
            all.filter_map(fits).min_by(|a, b| a.2.total_cmp(&b.2))
        };
        let hit = own.into_iter().find_map(fits).or_else(|| best(true)).or_else(|| best(false));
        hit.map(|(k, s, _)| (k, s))
    }
    pub(super) fn before(&self, link: u32) -> u32 {
        if self.links[link as usize].lane() {
            return NONE;
        }
        self.links.iter().position(|l| l.next.contains(&link)).map_or(NONE, |k| k as u32)
    }
}

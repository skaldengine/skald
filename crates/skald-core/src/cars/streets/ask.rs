use super::{How, Streets, watch::far};
use crate::world::World;
use glam::{Vec3, Vec3Swizzles};
use skald_drive::street::{Light, LinkKind, NONE, Rule};

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub pos: Vec3,
    pub dir: Vec3,
    pub road: String,
    pub speed: f32,
    pub away: f32,
}
impl Streets {
    pub fn lane(&self, p: Vec3, dir: Option<Vec3>) -> Option<Lane> {
        let net = &self.flow.net;
        let (link, s, away) = net.nearest(p, dir.map(|d| d.xz()))?;
        let l = &net.links[link as usize];
        let LinkKind::Lane { road, .. } = l.kind else { return None };
        let (pos, dir) = l.path.at(s);
        Some(Lane { pos, dir, road: net.roads.get(road as usize)?.clone(), speed: l.path.most(s), away })
    }
    pub fn signal(&self, p: Vec3, dir: Option<Vec3>) -> Option<(Light, f32)> {
        let net = &self.flow.net;
        let (link, s, _) = net.nearest(p, dir.map(|d| d.xz()))?;
        let l = &net.links[link as usize];
        let n = net.nodes.get(l.node as usize).filter(|n| l.node != NONE && n.rule == Rule::Lights)?;
        Some((n.light(l.node as usize, l.arm as usize, self.flow.now), l.path.len - s))
    }
    pub fn clear(&mut self, w: &mut World, p: Vec3, by: f32) -> usize {
        let mut eyes = self.watchers(w);
        eyes.push(p);
        let mut n = 0;
        for i in 0..self.seen.len() {
            let a = &self.flow.agents[i];
            let s = &self.seen[i];
            let own = w.get(s.thing).filter(|_| a.loose).map(|e| e.pos);
            if a.loose && own.is_none() || far(&[p], own.unwrap_or_else(|| a.spot(&self.flow.net, 0.0).0)) > by {
                continue;
            }
            if s.how != How::Away {
                w.remove(s.thing);
            }
            self.elsewhere(i, &eyes);
            n += 1;
        }
        n
    }
}

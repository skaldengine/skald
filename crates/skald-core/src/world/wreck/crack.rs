use super::{
    Grip, Lump, NONE,
    gape::{OPEN, wider},
    grip, holds, weaker,
};
use crate::{phys::Contact, world::World};
use glam::{Quat, Vec3};
use skald_asset::shatter::{Bond, Stuff};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug)]
pub struct Smash {
    pub at: Vec3,
    pub impulse: Vec3,
    pub radius: f32,
    pub speed: f32,
    pub felt: Option<u32>,
}
impl Smash {
    fn bite(&self) -> f32 {
        self.impulse.length() * self.edge()
    }
    fn edge(&self) -> f32 {
        (self.speed / 12.0).clamp(1.0, 9.0).sqrt()
    }
}
#[derive(Clone, Copy)]
pub(super) struct Tear {
    pub at: Vec3,
    pub area: f32,
    pub kind: Stuff,
}
const LASTING: f32 = 0.5;
const SPENT: f32 = 0.6;
const BUSY: u32 = 150;

const RUN: f32 = 2.6;

fn harm(s: &Smash, reach: f32, (at, area): (Vec3, f32), b: &Bond, turn: Quat, (g, tough): (&Grip, f32)) -> f32 {
    let (way, grain) = (at - s.at, turn * b.grain);
    let d = (way - grain * way.dot(grain) * (1.0 - 1.0 / RUN)).length() / reach;
    s.bite() * (-d * d).exp() / (area.max(g.least).max(1e-6) * tough)
}

impl World {
    pub fn smash(&mut self, id: u32, s: &Smash) -> f32 {
        let Some(shards) = self.wrecks.list.get(&id).map(|w| w.shards.clone()).or_else(|| self.breakable(id).cloned())
        else {
            return 0.0;
        };
        let g = grip(&shards);
        let j = s.bite();
        let reach = if s.radius > 0.0 { s.radius } else { g.reach * (1.0 + (1.0 + j / 60.0).ln() * 0.55) };
        let whole = !self.wrecks.list.contains_key(&id);
        if self.others.leads(self, id) {
            let push = vec![(0.7, 0.35); shards.pieces.len()];
            self.shove_chips(id, s, reach, &push);
            return 0.0;
        }
        if whole {
            let e = self.get(id).unwrap();
            let (at, turn, size) = (e.xform(), e.rot, (e.scale.x * e.scale.y * e.scale.z).powf(2.0 / 3.0));
            let spot = |b: &Bond| (at.transform_point3(b.at), b.area * size);
            let one = |b: &Bond| harm(s, reach, spot(b), b, turn, (&g, holds(&shards, b).0));
            let new: Vec<f32> = shards.bonds.iter().map(one).collect();
            if !self.wrecks.dents.contains_key(&id) && !new.iter().any(|h| *h > 0.15) {
                return 0.0;
            }
            let old = self.wrecks.dents.entry(id).or_insert_with(|| vec![0.0; new.len()]);
            let (mut torn, mut open, mut wide) = (false, vec![], false);
            for ((b, h), old) in shards.bonds.iter().zip(new).zip(old) {
                torn |= *old + h >= 1.0;
                let was = *old;
                *old += if *old + h < 1.0 && h > 0.15 { h * LASTING } else { 0.0 };
                wide |= wider(was, *old);
                if was <= OPEN && *old > OPEN {
                    let (at, area) = spot(b);
                    open.push(Tear { at, area, kind: weaker(&shards, b).kind });
                }
            }
            if !torn || !self.take_apart(id) {
                if wide {
                    self.others.cracked(id);
                }
                if !open.is_empty() {
                    self.tell_crack(id, &open);
                }
                return 0.0;
            }
        }
        let w = self.wrecks.list.get_mut(&id).unwrap();
        let mut hit: Vec<(f32, usize)> = vec![];
        for (k, b) in w.bonds.iter().enumerate() {
            let (spot, of) = ((w.bond_at(b), w.area(b.of)), &shards.bonds[b.of as usize]);
            hit.push((b.hurt + harm(s, reach, spot, of, w.turn(b), (&g, holds(&shards, of).0)), k));
        }
        let away: Vec<f32> = (0..w.chips.len()).map(|k| w.spot(k).distance_squared(s.at)).collect();
        let far = |k: usize| {
            let b = &w.shards.bonds[w.bonds[k].of as usize];
            away[b.a as usize].min(away[b.b as usize])
        };
        hit.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)).then(a.1.cmp(&b.1)));
        let (mut tears, mut open, mut left, mut wide) = (vec![], vec![], j * SPENT, false);
        for (h, k) in hit {
            let b = w.bonds[k];
            let cost = w.area(b.of) * holds(&shards, &shards.bonds[b.of as usize]).0 * (1.0 - b.hurt);
            if h >= 1.0 && (tears.is_empty() || cost <= left) {
                left -= cost;
                tears.push(w.tear(&b));
                w.bonds[k].hurt = f32::MAX;
            } else if h - b.hurt > 0.15 {
                w.bonds[k].hurt += ((h - b.hurt) * LASTING).min(0.9 - b.hurt.min(0.9));
                wide |= wider(b.hurt, w.bonds[k].hurt);
                if b.hurt <= OPEN && w.bonds[k].hurt > OPEN {
                    open.push(w.tear(&b));
                }
            }
        }
        w.bonds.retain(|b| b.hurt < f32::MAX);
        let knocked = w.knock(s);
        let loose = |c: &super::Chip| w.lump(c).is_some_and(|l| !l.fixed);
        let landed = s.felt.is_some_and(|k| k > 0 && w.chips.get(k as usize - 1).is_some_and(loose));
        let push = |c: &super::Chip| match s.felt {
            Some(_) if landed || loose(c) => (0.0, if whole { 0.35 } else { 0.0 }),
            _ => (0.7, 0.35),
        };
        let push: Vec<_> = w.chips.iter().map(push).collect();
        if tears.is_empty() && !knocked {
            self.shove_chips(id, s, reach, &push);
            if wide {
                self.others.cracked(id);
            }
            if !open.is_empty() {
                self.tell_crack(id, &open);
            }
            return 0.0;
        }
        self.part(id);
        self.shove_chips(id, s, reach, &push);
        self.others.broke(id, Some((s.at, s.impulse)));
        if !tears.is_empty() {
            self.tell_break(id, &tears);
        }
        ((1.0 - (left + j * (1.0 - SPENT)) / j.max(1e-3)) / s.edge()).clamp(0.12, 1.0)
    }
    pub(super) fn shove_chips(&mut self, id: u32, s: &Smash, reach: f32, push: &[(f32, f32)]) {
        let Some(w) = self.wrecks.list.get(&id) else { return };
        let wide = reach * if s.speed > 0.0 { 0.6 } else { 1.4 };
        let mut near: Vec<(usize, usize, f32, f32, Vec3)> = vec![];
        for (k, c) in w.chips.iter().enumerate().filter(|(_, c)| c.lump != NONE) {
            let (l, p) = (&w.clumps[c.lump as usize], w.spot(k));
            let d = p.distance(s.at) / wide;
            if !l.fixed && !l.dead && d < 2.0 {
                near.push((k, c.lump as usize, (-d * d).exp(), c.mass, p));
            }
        }
        let all: f32 = near.iter().map(|n| n.2 * n.3).sum();
        let j = s.impulse;
        for (of, l, k, mass, p) in near {
            let (ahead, aside) = push[of];
            let out = (p - s.at).normalize_or_zero() * j.length() * aside;
            let share = (j * ahead + out) * (k * mass / all.max(1e-3));
            self.phys.push_clump(w.clumps[l].body, share, p, 16.0);
        }
    }
    pub(super) fn part(&mut self, id: u32) {
        let now = self.time;
        let Some(w) = self.wrecks.list.get_mut(&id) else { return };
        let n = w.chips.len();
        let mut next: Vec<Vec<u32>> = vec![vec![]; n];
        for b in &w.bonds {
            let s = &w.shards.bonds[b.of as usize];
            next[s.a as usize].push(s.b);
            next[s.b as usize].push(s.a);
        }
        let mut group = vec![NONE; n];
        let mut groups: Vec<(u32, Vec<usize>, bool)> = vec![];
        for k in 0..n {
            if group[k] != NONE || w.chips[k].lump == NONE {
                continue;
            }
            let (me, lump) = (groups.len() as u32, w.chips[k].lump);
            let (mut all, mut held) = (vec![], false);
            let mut todo = VecDeque::from([k]);
            group[k] = me;
            while let Some(c) = todo.pop_front() {
                all.push(c);
                held |= w.chips[c].anchor && w.clumps[lump as usize].fixed;
                for &o in &next[c] {
                    if group[o as usize] == NONE && w.chips[o as usize].lump == lump {
                        group[o as usize] = me;
                        todo.push_back(o as usize);
                    }
                }
            }
            groups.push((lump, all, held));
        }
        for old in 0..w.clumps.len() as u32 {
            let l = w.clumps[old as usize].clone();
            if l.dead {
                continue;
            }
            let mut mine: Vec<&(u32, Vec<usize>, bool)> = groups.iter().filter(|g| g.0 == old).collect();
            mine.sort_by_key(|g| std::cmp::Reverse((g.2, g.1.len())));
            let stay = if l.fixed { mine.iter().filter(|g| g.2).count() } else { 1 };
            for g in mine.iter().skip(stay) {
                let bodies: Vec<_> = g.1.iter().map(|c| w.chips[*c].body).collect();
                let body = self.phys.split_clump(l.body, &bodies, id);
                let falls = l.fixed && w.is_building();
                for c in g.1.iter().filter(|_| falls) {
                    let (kg, at) = (w.chips[*c].mass, w.spot(*c));
                    w.fall.add(kg, at);
                }
                let to = w.clumps.len() as u32;
                let wait = 1.0;
                g.1.iter().for_each(|c| w.chips[*c].lump = to);
                let count = g.1.len() as u32;
                let (calm, laid) = (0.0, false);
                w.clumps.push(Lump { body, fixed: false, count, calm, laid, fade: 0.0, born: now, wait, ..l });
            }
            let left: usize = mine.iter().take(stay).map(|g| g.1.len()).sum();
            let l = &mut w.clumps[old as usize];
            l.count = left as u32;
            if left == 0 {
                self.phys.drop_clump(l.body);
                l.dead = true;
            } else if mine.len() > stay {
                self.phys.settle_clump(l.body);
            }
        }
        w.busy = BUSY;
        w.truss.stir(1);
        self.wrecks.patience(id, &self.scene.physics, &mut self.rng);
    }
    pub(crate) fn feel_wrecks(&mut self, touches: &[Contact]) {
        if self.wrecks.kinds.is_empty() {
            return;
        }
        self.feel_falls(touches);
        for t in touches.iter().flat_map(|t| [*t, t.flip()]) {
            if t.a.id == t.b.id || t.speed < 1.2 || self.grind(&t) {
                continue;
            }
            let s =
                Smash { at: t.pos, impulse: -t.normal * t.impulse, radius: 0.0, speed: t.speed, felt: Some(t.a.part) };
            let used = self.smash(t.a.id, &s);
            if used > 0.0 {
                self.phys.go_on(t.b, t.a.id, -t.normal, t.speed * (1.0 - used) * 0.9);
            }
        }
    }
}

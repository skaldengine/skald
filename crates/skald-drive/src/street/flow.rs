//! Alle Autos im Verkehr einen Schritt weiter: Abstand, Tempo, Glied für Glied. Jedes entscheidet nach dem Stand vor dem
//! Schritt, deshalb ist die Reihenfolge gleichgültig und jeder Lauf derselbe.
use super::{
    agent::{Agent, Kind, NONE, roll},
    net::Net,
    things::{See, Thing},
};
use glam::{Vec3, Vec3Swizzles};
use std::sync::Arc;

/// Wie vor Kurven gebremst wird, m/s²
const CALM: f32 = 1.8;
/// Härter kann keiner, m/s²
const HARD: f32 = 8.5;
/// Abstand im Stand, m, und zum Vordermann, s
const STAND: f32 = 2.0;
const APART: f32 = 1.2;
/// So weit sieht einer voraus, m
const SIGHT: f32 = 80.0;

/// Was dabei geschah: Dieses Auto hat gehupt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note(pub usize);

#[derive(Clone, Debug)]
pub struct Flow {
    pub net: Arc<Net>,
    pub kinds: Arc<[Kind]>,
    pub agents: Vec<Agent>,
    /// Uhr der Ampeln
    pub now: f64,
    pub notes: Vec<Note>,
    /// Autos, nach Glied und Ort geordnet, und wo jedes Glied darin anfängt
    order: Vec<u32>,
    first: Vec<u32>,
}
struct Act {
    pull: f32,
    see: Option<See>,
    goes: bool,
}
/// Beschleunigung hinter einem, der `gap` Meter voraus `ahead` m/s fährt
fn follow(v: f32, want: f32, gap: f32, ahead: f32, pull: f32) -> f32 {
    let free = (pull * (1.0 - (v / want.max(0.5)).powi(4))).max(-3.0);
    let need = STAND + (v * APART + v * (v - ahead) / (2.0 * (pull * 2.2).sqrt())).max(0.0);
    (free - pull * (need / gap.max(0.1)).powi(2)).clamp(-HARD, pull)
}

impl Flow {
    /// `shares`: wie oft jede Sorte vorkommt
    pub fn new(net: Arc<Net>, kinds: Vec<Kind>, shares: &[f32], count: usize, seed: u64) -> Self {
        let mut dice = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let longest = kinds.iter().fold(2.5f32, |m, k| m.max(k.long));
        let count = if kinds.is_empty() { 0 } else { count.min((net.length / (longest * 2.0 + 5.0)) as usize) };
        let all: f32 = shares.iter().sum();
        let mut agents = Vec::with_capacity(count);
        let lanes: Vec<u32> = (0..net.links.len() as u32).filter(|l| net.links[*l as usize].lane()).collect();
        let (mut lane, mut from) = (0, 0.0);
        for i in 0..count {
            let at = (i as f32 + 0.4 * roll(&mut dice)) * net.length / count as f32;
            while lane + 1 < lanes.len() && at > from + net.links[lanes[lane] as usize].path.len {
                from += net.links[lanes[lane] as usize].path.len;
                lane += 1;
            }
            let mut left = roll(&mut dice) * all;
            let kind = shares.iter().position(|s| {
                left -= s;
                left < 0.0
            });
            let kind = kind.unwrap_or(0).min(kinds.len() - 1) as u16;
            let link = lanes[lane];
            let path = &net.links[link as usize].path;
            let s = (at - from).clamp(0.0, path.len);
            let seed = dice ^ ((i as u64) << 32);
            let mut a = Agent::new(kind, link, s, seed);
            a.v = path.most(s) * 0.7;
            a.choose(&net);
            agents.push(a);
        }
        let mut f = Self { net, kinds: kinds.into(), agents, now: 0.0, notes: vec![], order: vec![], first: vec![] };
        f.sort();
        f
    }
    fn sort(&mut self) {
        let a = &self.agents;
        self.order.clear();
        self.order.extend((0..a.len() as u32).filter(|i| !a[*i as usize].loose));
        self.order.sort_unstable_by(|x, y| {
            let (p, q) = (&a[*x as usize], &a[*y as usize]);
            p.link.cmp(&q.link).then(p.s.total_cmp(&q.s)).then(x.cmp(y))
        });
        self.first.clear();
        self.first.resize(self.net.links.len() + 1, 0);
        for i in &self.order {
            self.first[a[*i as usize].link as usize + 1] += 1;
        }
        for k in 1..self.first.len() {
            self.first[k] += self.first[k - 1];
        }
    }
    /// Wer auf diesem Glied fährt, von hinten nach vorn
    pub(super) fn on(&self, link: u32) -> impl DoubleEndedIterator<Item = (usize, &Agent)> {
        let k = link as usize;
        let all = &self.order[self.first[k] as usize..self.first[k + 1] as usize];
        all.iter().map(|i| (*i as usize, &self.agents[*i as usize]))
    }
    pub(super) fn kind(&self, a: &Agent) -> Kind {
        self.kinds[a.kind as usize]
    }
    /// Der Nächste davor: Meter von Stoßstange zu Stoßstange, sein Tempo
    fn ahead(&self, i: usize) -> Option<(f32, f32)> {
        let a = &self.agents[i];
        let long = self.kind(a).long;
        let gap = |far: f32, b: &Agent| (far - long - self.kind(b).long, b.v);
        if let Some((_, b)) = self.on(a.link).find(|(j, b)| (b.s, *j) > (a.s, i)) {
            return Some(gap(b.s - a.s, b));
        }
        let mut far = self.net.links[a.link as usize].path.len - a.s;
        let mut link = a.next;
        while link != NONE && far < SIGHT {
            if let Some((_, b)) = self.on(link).find(|(j, _)| *j != i) {
                return Some(gap(far + b.s, b));
            }
            let l = &self.net.links[link as usize];
            far += l.path.len;
            // Was danach kommt, steht nur auf einer Kreuzung schon fest
            link = if l.lane() { NONE } else { l.next.first().copied().unwrap_or(NONE) };
        }
        None
    }
    /// So schnell will es hier fahren
    fn want(&self, a: &Agent) -> f32 {
        let l = &self.net.links[a.link as usize].path;
        let here = l.most(a.s) * a.temper;
        if a.next == NONE {
            return here;
        }
        let then = self.net.links[a.next as usize].path.most(0.0) * a.temper;
        here.min((then * then + 2.0 * CALM * (l.len - a.s).max(0.0)).sqrt())
    }
    fn act(&self, i: usize, things: &[Thing]) -> Act {
        let a = &self.agents[i];
        let kind = self.kind(a);
        let mut want = self.want(a);
        let see = self.look(i, things);
        if let Some(s) = &see {
            want = want.min(s.most);
        }
        let mut pull = follow(a.v, want, f32::MAX, 0.0, kind.pull);
        let thing = see.as_ref().and_then(|s| s.lead);
        let gate = self.gate(i);
        for (gap, v) in [self.ahead(i), gate, thing].into_iter().flatten() {
            pull = pull.min(follow(a.v, want, gap, v, kind.pull));
        }
        Act { pull, see, goes: self.goes(i, gate) }
    }
    pub fn step(&mut self, dt: f32, things: &[Thing]) {
        self.now += f64::from(dt);
        self.notes.clear();
        if dt <= 0.0 || self.agents.is_empty() {
            return;
        }
        self.sort();
        // Wer gerade auf der Gegenspur vorbeifährt, ist auch für die anderen ein Hindernis
        let mut all = things.to_vec();
        for (i, a) in self.agents.iter().enumerate().filter(|(_, a)| !a.loose && a.aside.abs() > 1.3) {
            let ((pos, dir), k) = (a.spot(&self.net, 0.0), self.kind(a));
            all.push(Thing { who: i as u32, pos, vel: dir * a.v, dir, long: k.long, half: k.half });
        }
        let acts: Vec<Option<Act>> =
            (0..self.agents.len()).map(|i| (!self.agents[i].loose).then(|| self.act(i, &all))).collect();
        let net = self.net.clone();
        for (i, act) in acts.into_iter().enumerate() {
            let (a, Some(act)) = (&mut self.agents[i], act) else { continue };
            a.v = (a.v + act.pull * dt).max(0.0);
            a.goes = act.goes;
            a.s += a.v * dt;
            a.wait = if a.v < 0.3 {
                a.wait + dt
            } else if a.v > 2.0 {
                0.0
            } else {
                a.wait
            };
            let goal = act.see.as_ref().map_or(0.0, |s| s.aside);
            let rate = (0.25 * a.v + 0.1).min(1.4) * dt;
            a.aside += (goal - a.aside).clamp(-rate, rate);
            // Was steht, sieht er schon von weitem und fährt daran vorbei, statt erst dahinter anzuhalten
            let lead = act.see.as_ref().and_then(|s| s.lead);
            let stuck = lead.is_some_and(|l| l.0 < 7.0 && a.v < 0.5 || l.0 < 35.0 && l.1 < 0.3);
            a.held = if stuck { a.held + dt } else { (a.held - dt * 0.5).clamp(0.0, 4.0) };
            a.horn -= dt;
            if a.horn <= 0.0 && act.see.is_some_and(|s| s.honk) {
                a.horn = 2.5 + 3.0 * a.roll();
                self.notes.push(Note(i));
            }
            let a = &mut self.agents[i];
            // Über das Ende hinaus: weiter auf dem nächsten Glied
            while a.s > net.links[a.link as usize].path.len {
                let len = net.links[a.link as usize].path.len;
                if a.next == NONE {
                    (a.s, a.v) = (len, 0.0);
                    break;
                }
                (a.s, a.prev, a.link) = (a.s - len, a.link, a.next);
                a.choose(&net);
            }
        }
    }
    /// Woandershin, wo keiner aus `away` es sieht: näher als `far` Meter ist es dann niemandem
    pub fn recycle(&mut self, i: usize, away: &[Vec3], far: f32) -> bool {
        let net = self.net.clone();
        for _ in 0..12 {
            let a = &mut self.agents[i];
            let at = a.roll() * net.length;
            let mut from = 0.0;
            let hit = net.links.iter().enumerate().filter(|(_, l)| l.lane()).find_map(|(k, l)| {
                from += l.path.len;
                (from >= at).then_some((k as u32, l.path.len - (from - at)))
            });
            let Some((link, s)) = hit else { return false };
            let p = net.links[link as usize].path.at(s).0;
            let seen = away.iter().any(|e| e.xz().distance(p.xz()) < far);
            let taken = self.agents.iter().any(|b| !b.loose && b.link == link && (b.s - s).abs() < 14.0);
            if seen || taken {
                continue;
            }
            let a = &mut self.agents[i];
            let (kind, dice) = (a.kind, a.dice);
            *a = Agent::new(kind, link, s, dice);
            a.v = net.links[link as usize].path.most(s) * 0.7;
            a.choose(&net);
            return true;
        }
        false
    }
    /// Zurück auf die Spur, wenn es nah genug und in ihrer Richtung steht
    pub fn rejoin(&mut self, i: usize, pos: Vec3, dir: Vec3) -> bool {
        let Some((link, s, far)) = self.net.nearest(pos, Some(dir.xz())) else { return false };
        let (at, way) = self.net.links[link as usize].path.at(s);
        if far > 2.6 || way.xz().normalize_or_zero().dot(dir.xz().normalize_or_zero()) < 0.9 {
            return false;
        }
        let net = self.net.clone();
        let a = &mut self.agents[i];
        (a.link, a.prev, a.s, a.v, a.loose, a.goes) = (link, NONE, s, 0.0, false, false);
        (a.wait, a.held) = (0.0, 0.0);
        a.aside = (pos - at).dot(super::path::right(way));
        a.choose(&net);
        true
    }
}

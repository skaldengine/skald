use super::{agent::Agent, flow::Flow};
use glam::{Vec2, Vec3, Vec3Swizzles};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub who: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub dir: Vec3,
    pub long: f32,
    pub half: f32,
}
pub(super) struct See {
    pub lead: Option<(f32, f32)>,
    pub aside: f32,
    pub most: f32,
    pub honk: bool,
}
const STEP: f32 = 2.0;
const MOST: usize = 28;
const CLEAR: f32 = 0.35;
const PASS: f32 = 6.5;

struct Spot {
    gap: f32,
    v: f32,
    from: f32,
    to: f32,
}
impl Spot {
    fn hits(&self, x: f32) -> bool {
        x > self.from && x < self.to
    }
}

impl Flow {
    pub(super) fn look(&self, i: usize, things: &[Thing]) -> Option<See> {
        let a = &self.agents[i];
        let here = a.spot(&self.net, 0.0).0;
        let kind = self.kind(a);
        let reach = kind.long + 7.0 + a.v * 2.6;
        let near = |t: &&Thing| {
            let far = reach + t.long + 4.0;
            t.who != i as u32 && t.pos.distance_squared(here) < far * far && (t.pos.y - here.y).abs() < 4.0
        };
        let mut near = things.iter().filter(near).peekable();
        near.peek()?;
        let centre = Agent { aside: 0.0, ..a.clone() };
        let n = ((reach / STEP).ceil() as usize).min(MOST);
        let way: Vec<(Vec2, Vec2)> = (0..=n)
            .map(|k| {
                let (p, d) = centre.spot(&self.net, k as f32 * STEP);
                (p.xz(), d.xz().normalize_or(Vec2::NEG_Y))
            })
            .collect();
        let all: Vec<Spot> = near.filter_map(|t| spot(&way, t, a.v, kind.long, kind.half)).collect();
        let first = all.iter().filter(|s| s.hits(0.0) || s.hits(a.aside)).min_by(|x, y| x.gap.total_cmp(&y.gap))?;
        let pass = self.around(a, kind.half, first, &all);
        let still = all.iter().filter(|s| s.gap > -0.8 && (s.hits(a.aside) || pass.is_none() && s.hits(0.0)));
        let lead = still.map(|s| (s.gap, s.v)).min_by(|x, y| x.0.total_cmp(&y.0));
        let most = if pass.is_some() && first.gap < 20.0 { PASS.max(first.v + 3.0) } else { f32::MAX };
        let honk = lead.is_some_and(|(gap, v)| gap < 4.0 + a.v * 1.3 && v < a.v - 3.0) || a.held > 3.5;
        Some(See { lead, aside: pass.unwrap_or(a.aside), most, honk })
    }
    fn around(&self, a: &Agent, half: f32, s: &Spot, all: &[Spot]) -> Option<f32> {
        let link = &self.net.links[a.link as usize];
        let hand = self.net.hand;
        let play = (link.width * 0.5 - half).max(0.0);
        let edge = play + 0.5;
        let mid = if s.v < 1.5 && (a.held > 1.5 || a.aside.abs() > 0.8) && self.clear(a) {
            link.width + play
        } else {
            play + 0.2
        };
        let fits = |x: &f32| {
            let out = *x * hand;
            out <= edge && -out <= mid && all.iter().all(|o| o.gap > s.gap + 14.0 || !o.hits(*x))
        };
        let ways = [s.from - 0.01, s.to + 0.01];
        let best = ways.into_iter().filter(fits).min_by(|x, y| (x - a.aside).abs().total_cmp(&(y - a.aside).abs()));
        if best.is_none() && fits(&0.0) { Some(0.0) } else { best }
    }
    fn clear(&self, a: &Agent) -> bool {
        let link = &self.net.links[a.link as usize];
        if !link.lane() || link.facing.is_empty() || link.path.len - a.s < 25.0 && a.aside.abs() < 1.0 {
            return false;
        }
        link.facing.iter().all(|f| {
            let at = self.net.links[*f as usize].path.len - a.s;
            self.on(*f).all(|(_, b)| b.s < at - 60.0 || b.s > at + 6.0 || b.v < 0.2 && b.s < at - 25.0)
        })
    }
}
fn spot(way: &[(Vec2, Vec2)], t: &Thing, v: f32, long: f32, half: f32) -> Option<Spot> {
    let p = t.pos.xz();
    let far = |k: &usize| way[*k].0.distance_squared(p);
    let k = (0..way.len()).min_by(|x, y| far(x).total_cmp(&far(y)))?;
    let (q, d) = way[k];
    let right = Vec2::new(-d.y, d.x);
    let along = k as f32 * STEP + (p - q).dot(d);
    let dir = t.dir.xz().normalize_or(d);
    let (deep, wide) = (dir.dot(d).abs(), dir.dot(right).abs());
    let gap = along - long - (deep * t.long + wide * t.half);
    if along < gap - along {
        return None;
    }
    let (ahead, across) = (t.vel.xz().dot(d), t.vel.xz().dot(right));
    let room = half + wide * t.long + deep * t.half + CLEAR;
    let at = (p - q).dot(right);
    let soon = (gap.max(0.0) / (v - ahead).max(1.0)).min(2.2);
    let then = at + across * soon;
    Some(Spot { gap, v: ahead.max(0.0), from: at.min(then) - room, to: at.max(then) + room })
}

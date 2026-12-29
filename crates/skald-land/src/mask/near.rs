use super::{Known, Setting};
use crate::{noise::smooth, spread::Spread};
use anyhow::{Result, bail};
use glam::Vec2;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    All,
    Cut,
    Bar,
    Rapid,
}
#[derive(Clone, Debug)]
pub(super) struct Rule {
    lines: Vec<u32>,
    spread: Option<Arc<Spread>>,
    part: Part,
    lakes: bool,
    sea: bool,
    caves: Vec<usize>,
    cliffs: bool,
    far: f32,
    pub away: bool,
}
const FRAY: f32 = 0.55;
const FEW: usize = 4;

impl Rule {
    pub fn new(name: &str, far: f32, away: bool, k: &Known) -> Result<Self> {
        let of = |kind: &str| (0..k.lines.len() as u32).filter(|i| k.lines[*i as usize].is(kind)).collect::<Vec<_>>();
        let mut r = Self {
            lines: of(name),
            spread: None,
            part: Part::All,
            lakes: false,
            sea: false,
            caves: vec![],
            cliffs: false,
            far: far.max(0.0),
            away,
        };
        if !r.lines.is_empty() {
            r.sort(k);
            return Ok(r);
        }
        match name {
            "water" => (r.lines, r.lakes, r.sea) = (of("river"), true, true),
            "cut_bank" => (r.lines, r.part) = (of("river"), Part::Cut),
            "bar" => (r.lines, r.part) = (of("river"), Part::Bar),
            "rapid" => (r.lines, r.part) = (of("river"), Part::Rapid),
            "lake" => r.lakes = true,
            "sea" => r.sea = true,
            "cave" | "cliff" => {
                let Some(all) = k.volumes else {
                    bail!(
                        "near/away: '{name}' is known only when the shape is done. Grounds, plants and regions may ask"
                    );
                };
                r.cliffs = name == "cliff";
                r.caves = (0..all.len()).filter(|i| !r.cliffs && !all[*i].is_empty()).collect();
            }
            "river" | "road" | "path" | "fence" | "wall" | "cable" | "line" => {}
            _ if k.lakes.iter().any(|l| l == name) => r.lakes = true,
            _ => {
                let all = k.volumes.unwrap_or_default();
                r.caves = (0..all.len()).filter(|i| all[*i] == name).collect();
                if r.caves.is_empty() {
                    let caves = all.iter().filter(|n| !n.is_empty() && *n != "cave");
                    let all: Vec<&str> = k.lines.iter().map(|l| &l.name).chain(caves).map(|n| n.as_str()).collect();
                    bail!(
                        "near/away: '{name}' is no spline, river or cave. Kinds: road, path, river, lake, sea, water, \
                         fence, wall, cable, line, cut_bank, bar, rapid, cave, cliff. Names: {}",
                        all.join(", ")
                    );
                }
            }
        }
        r.sort(k);
        Ok(r)
    }
    fn sort(&mut self, k: &Known) {
        if self.lines.len() > FEW {
            let one = |i: &u32| (*i as usize, &k.lines[*i as usize]);
            let last = self.edges().3;
            let all = self.lines.iter().map(one).map(|(i, l)| (i, &l.way, l.widest * 0.5 + last));
            self.spread = Some(Arc::new(Spread::of(all)));
        }
    }
    fn edges(&self) -> (f32, f32, f32, f32) {
        let (a, b) = (self.far * 0.75, self.far * 1.25 + 0.01);
        (a, b, a - self.far * FRAY, b + self.far * FRAY)
    }
    pub fn close(&self, p: Vec2, height: f32, s: &Setting, fray: &mut dyn FnMut() -> f32) -> f32 {
        let (a, b, first, last) = self.edges();
        let (mut d, mut k) = (last, 1.0);
        for i in self.spread.as_ref().map_or(&self.lines[..], |all| all.at(p)) {
            let l = &s.lines[*i as usize];
            let Some(n) = l.way.within(p, d + l.widest * 0.5) else { continue };
            let half = l.way.at(n.s).width * 0.5;
            let own = (n.away - half).max(0.0);
            if own >= d {
                continue;
            }
            let part = match self.part {
                Part::All => 1.0,
                Part::Rapid => l.wild(n.s),
                Part::Cut => smooth(0.12, 0.5, l.outer(n.s, n.side, half)),
                Part::Bar => smooth(0.12, 0.5, -l.outer(n.s, n.side, half)),
            };
            if part > 0.0 {
                (d, k) = (own, part);
            }
        }
        let mut other = last;
        if self.lakes {
            other = s.lakes.map_or(other, |f| other.min(f.linear(p)));
        }
        if self.sea
            && let Some(sea) = s.sea
        {
            other = other.min((height - sea).max(0.0) * 6.0);
        }
        for i in &self.caves {
            other = s.volumes.get(*i).map_or(other, |v| other.min(v.away(p)));
        }
        if self.cliffs {
            other = s.maps.and_then(|m| m.foot.get()).map_or(other, |f| other.min(f.linear(p)));
        }
        if other < d {
            (d, k) = (other, 1.0);
        }
        if d >= last {
            return 0.0;
        }
        if d > first {
            d += fray() * self.far * FRAY;
        }
        k * (1.0 - smooth(a, b, d))
    }
}

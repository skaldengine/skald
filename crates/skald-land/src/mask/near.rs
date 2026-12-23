//! `near` und `away`: wie nah eine Stelle an etwas liegt, das das Land kennt. Linien, Seen und das Meer, dazu was von
//! selbst entsteht: die beiden Ufer einer Biegung, Stromschnellen, der Eingang einer Höhle, der Fuß einer Felswand.
use super::{Known, Setting};
use crate::noise::smooth;
use anyhow::{Result, bail};
use glam::Vec2;

/// Welche Strecken eines Flusses zählen
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    All,
    /// Das äußere Ufer einer Biegung: Hier nagt das Wasser
    Cut,
    /// Das innere: Hier legt es seinen Kies ab
    Bar,
    /// Wo es steil hinabgeht
    Rapid,
}
#[derive(Clone, Debug)]
pub(super) struct Rule {
    lines: Vec<usize>,
    part: Part,
    lakes: bool,
    sea: bool,
    /// Nummern der Körper, die Höhlen sind
    caves: Vec<usize>,
    cliffs: bool,
    far: f32,
    pub away: bool,
}
/// Um so viel von `far` verschiebt sich der Rand höchstens, wenn er ausgefranst ist
const FRAY: f32 = 0.55;

impl Rule {
    pub fn new(name: &str, far: f32, away: bool, k: &Known) -> Result<Self> {
        let of = |kind: &str| (0..k.lines.len()).filter(|i| k.lines[*i].is(kind)).collect::<Vec<_>>();
        let mut r = Self {
            lines: of(name),
            part: Part::All,
            lakes: false,
            sea: false,
            caves: vec![],
            cliffs: false,
            far: far.max(0.0),
            away,
        };
        // Wer eine Linie so genannt hat, meint sie
        if !r.lines.is_empty() {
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
        Ok(r)
    }
    /// 1 = nah, 0 = fern. `fray`: um welchen Teil von [`FRAY`] sich der Rand hier verschiebt, −1 bis 1. Gefragt wird nur,
    /// wo es darauf ankommt
    pub fn close(&self, p: Vec2, height: f32, s: &Setting, fray: &mut dyn FnMut() -> f32) -> f32 {
        let (a, b) = (self.far * 0.75, self.far * 1.25 + 0.01);
        let (first, last) = (a - self.far * FRAY, b + self.far * FRAY);
        let (mut d, mut k) = (last, 1.0);
        for i in &self.lines {
            let l = &s.lines[*i];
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
            // Wie weit das Meer ist, sagt die Höhe darüber gut genug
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

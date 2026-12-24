//! Schritte aus vielen Teilen, etwa ein eingefügtes Viertel. Alle Straßen kommen auf einmal: Bei jeder einzelnen
//! müsste die ganze Stadt kurz anhalten.
use super::*;
use crate::roads::{Curve, Seg};

/// Eine Straße in der Liste: gebaut oder abgerissen
pub(super) struct Street {
    pub kind: usize,
    pub curve: Curve,
    pub built: bool,
}
impl From<Street> for Step {
    fn from(s: Street) -> Self {
        Step::Road { kind: s.kind, curve: s.curve, built: s.built }
    }
}
impl Town {
    /// Steht inzwischen etwas im Weg, bleibt nur dieser Teil weg
    pub(super) fn turn_many(&mut self, s: &mut Stage, all: Vec<Step>, back: bool) -> Result<Step> {
        let (mut roads, mut rest) = (vec![], vec![]);
        for st in all {
            match st {
                Step::Road { kind, curve, built } => roads.push(Street { kind, curve, built }),
                st => rest.push(st),
            }
        }
        let mut done: Vec<Step> = vec![];
        if !back {
            // Häuser brauchen ihre Straße
            done.extend(self.relay(s, std::mem::take(&mut roads), back).into_iter().map(Step::from));
        } else {
            rest.reverse();
        }
        let (mut some, mut why) = (vec![], None);
        for st in rest {
            match self.turn(s, st, back) {
                Ok(st) => some.push(st),
                Err(e) => why = why.or(Some(e)),
            }
        }
        if back {
            some.reverse();
            done.extend(self.relay(s, roads, back).into_iter().map(Step::from));
        }
        done.extend(some);
        if done.is_empty() {
            return Err(why.unwrap_or_else(|| anyhow::anyhow!("something else is there now")));
        }
        Ok(Step::Many(done))
    }
    /// Diese Straßen noch einmal bauen oder abreißen, oder rückwärts. Zurück kommen die, bei denen es ging
    pub(super) fn relay(&mut self, s: &mut Stage, all: Vec<Street>, back: bool) -> Vec<Street> {
        let (up, mut done): (Vec<Street>, Vec<Street>) = all.into_iter().partition(|r| r.built != back);
        let mut gone: Vec<u32> = done.iter().flat_map(|r| self.lying(r)).collect();
        gone.sort_unstable();
        gone.dedup();
        if !gone.is_empty() {
            self.tear_up(s, &gone);
        }
        let new = self.pave_all(s, &up.iter().map(|r| (r.kind, &r.curve)).collect::<Vec<_>>());
        done.extend(up.into_iter().zip(new).filter_map(|(r, new)| new.then_some(r)));
        for r in done.iter().filter(|r| r.built) {
            let money = (r.curve.len() * self.roads.kinds[r.kind].cost).round();
            self.pay_road(if back { -money } else { money });
        }
        done
    }
    /// Stücke, die auf dieser Linie liegen: Kreuzungen haben sie inzwischen vielleicht geteilt
    fn lying(&self, r: &Street) -> Vec<u32> {
        let (lo, hi) = r.curve.bounds();
        let on = |g: &Seg| {
            let at = |k: f32| g.curve.at(g.curve.len() * k);
            let near = |p: Vec2| p.cmpge(lo - 1.0).all() && p.cmple(hi + 1.0).all() && r.curve.nearest(p).1 < 0.5;
            g.kind as usize == r.kind && [0.25, 0.5, 0.75].into_iter().all(|k| near(at(k)))
        };
        self.roads.live().filter(|g| on(g.1)).map(|g| g.0).collect()
    }
}

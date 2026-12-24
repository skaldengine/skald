//! Ein Stück Fabrik kopieren und einfügen, in Vierteldrehungen.
use super::*;
use crate::{
    deed::named,
    desc::{PartIs, StartPart},
    table::HEADING,
    town::Piece,
};
use anyhow::{Result, ensure};
use glam::Vec2;
use std::collections::HashSet;

impl Factory {
    /// Alles in dieser Fläche, um eine Mitte, die auf dem Raster liegt
    pub fn copy(&self, s: &Stage, area: &[Vec2]) -> Piece {
        let mut out = Piece::default();
        if area.len() < 3 {
            return out;
        }
        let all = self.within(s, area);
        let feet = || {
            let one = |(t, r): &(usize, usize)| {
                let (p, t) = (self.part(s, *t, *r), &s.tables[*t]);
                let at = Vec2::new(t.f(X)[*r], t.f(Z)[*r]);
                let [w, h] = wide(p.size, t.u(TURN)[*r]);
                let half = Vec2::new(w as f32, h as f32) * 0.5 * self.grid.g.cell;
                (at - half, at + half)
            };
            all.iter().map(one)
        };
        let (lo, hi) = feet().fold((Vec2::MAX, Vec2::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        if all.is_empty() {
            return out;
        }
        // Auf einem ganzen Feld: Nach jeder Vierteldrehung liegt alles wieder auf Feldern
        let mid = (lo + hi) * 0.5;
        let mid = self.grid.g.mid(self.grid.g.at(mid.x, mid.y));
        for (table, r) in all {
            let (p, t) = (self.part(s, table, r), &s.tables[table]);
            let at = Vec2::new(t.f(X)[r], t.f(Z)[r]) - mid;
            let name = |v: u32, all: &dyn Fn(usize) -> String| (v as usize).checked_sub(1).map(all).unwrap_or_default();
            let recipe = if table == MACHINES && p.recipes.len() > 1 { t.u(RECIPE)[r] } else { 0 };
            out.parts.push(StartPart {
                kind: p.name.clone(),
                pos: ((at * 1000.0).round() / 1000.0).into(),
                yaw: t.f(HEADING)[r].rem_euclid(360.0),
                recipe: name(recipe, &|k| self.list.recipes[k].name.clone()),
                only: name(t.u(ONLY)[r], &|k| self.list.goods[k].clone()),
            });
        }
        out
    }
    pub fn try_paste(&self, s: &Stage, p: &Piece, at: Vec2, yaw: f32) -> Result<Trial> {
        ensure!(at.is_finite() && yaw.is_finite(), "this is no place: something was divided by zero");
        p.check()?;
        // Die Mitte einer Kopie liegt in der Mitte eines Feldes
        let at = at.clamp(self.grid.g.from, self.grid.g.to() - self.grid.g.cell * 0.5);
        let at = self.grid.g.mid(self.grid.g.at(at.x, at.y));
        self.try_parts(s, &p.turned(at, yaw_of(turn_of(yaw))).parts)
    }
    /// Diese Teile genau dort, wo sie stehen sollen. Schienen kommen vor den Wagen, die darauf stehen
    pub(super) fn try_parts(&self, s: &Stage, all: &[StartPart]) -> Result<Trial> {
        let mut parts: Vec<(usize, &StartPart)> = vec![];
        for b in all {
            parts.push((named(self.list.parts.iter().map(|p| &p.name), "part", &b.kind)?, b));
        }
        parts.sort_by_key(|p| self.list.parts[p.0].table == WAGONS);
        let mut t = Trial::default();
        let (mut taken, mut laid) = (HashSet::new(), HashSet::new());
        for (kind, b) in parts {
            let part = &self.list.parts[kind];
            let mut f = self.placed(s, kind, b.pos.into(), turn_of(b.yaw));
            if part.table == WAGONS && laid.contains(&f.cell) {
                f.why.clear();
            }
            f.recipe = number(self.list.recipes.iter().map(|r| &r.name), &b.recipe);
            f.recipe *= part.recipes.contains(&(f.recipe as usize).wrapping_sub(1)) as u32;
            f.only = number(self.list.goods.iter(), &b.only);
            if f.ok() && f.same {
                f.why = "this is here already".into();
            }
            if f.ok() && part.table != WAGONS {
                let cells: Vec<usize> = self.grid.foot(f.cell, part.size, f.turn).collect();
                if cells.iter().any(|c| taken.contains(c)) {
                    f.why = "two parts want the same place".into();
                } else {
                    taken.extend(cells);
                    if matches!(part.is, PartIs::Rail | PartIs::Switch) {
                        laid.insert(f.cell);
                    }
                }
            }
            t.parts.push(f);
        }
        if t.fits().0 == 0 {
            let why = t.parts.first().map(|f| f.why.clone());
            t.why = why.unwrap_or_else(|| "there is nothing in this copy".into());
        }
        self.add_up(&mut t);
        Ok(t)
    }
    /// Alles einfügen, was passt, als ein einziger Schritt zum Zurücknehmen. Gibt zurück, wie vieles es war
    pub fn paste(&mut self, s: &mut Stage, p: &Piece, at: Vec2, yaw: f32) -> Result<usize> {
        self.fresh(s);
        let t = self.try_paste(s, p, at, yaw)?;
        ensure!(t.ok(), "{}", t.why);
        Ok(self.put_all(s, t.parts.into_iter().filter(Fit::ok).collect()))
    }
}
/// Der wievielte so heißt, plus eins. 0 = keiner
fn number<'a>(mut all: impl Iterator<Item = &'a String>, n: &str) -> u32 {
    all.position(|x| x == n).map_or(0, |k| k as u32 + 1)
}

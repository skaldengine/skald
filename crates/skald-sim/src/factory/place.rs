//! Passt es hier, und was kostet es? Vorschau und Bauen fragen dieselben Funktionen.
use super::*;
use crate::{
    desc::PartIs,
    ground::{STEEP, WATER},
    rule::CELLS,
};
use glam::Vec2;

/// Antwort für ein Teil
#[derive(Clone, Debug, Default)]
pub struct Fit {
    pub kind: usize,
    /// Leer = es geht
    pub why: String,
    pub at: Vec2,
    pub yaw: f32,
    pub cell: usize,
    pub turn: u32,
    pub money: f32,
    /// Was dafür weicht: Tabelle und Zeile
    pub takes: Vec<(usize, usize)>,
    /// Rezept plus eins und Ware plus eins, von einer Kopie
    pub recipe: u32,
    pub only: u32,
    /// Genau das steht hier schon
    pub same: bool,
}
impl Fit {
    pub fn ok(&self) -> bool {
        self.why.is_empty()
    }
}
/// Antwort für mehrere auf einmal: eine Linie oder eine Kopie
#[derive(Clone, Debug, Default)]
pub struct Trial {
    pub why: String,
    pub money: f32,
    pub parts: Vec<Fit>,
}
impl Trial {
    pub fn ok(&self) -> bool {
        self.why.is_empty()
    }
    /// So viele passen, und so viele sind es
    pub fn fits(&self) -> (usize, usize) {
        (self.parts.iter().filter(|f| f.ok()).count(), self.parts.len())
    }
}
fn article(n: &str) -> String {
    let n = n.replace('_', " ");
    if n.starts_with(['a', 'e', 'i', 'o', 'u']) { format!("an {n}") } else { format!("a {n}") }
}
impl Factory {
    pub fn fits(&self, s: &Stage, kind: usize, at: Vec2, yaw: f32) -> Fit {
        let mut f = self.placed(s, kind, at, turn_of(yaw));
        if f.ok() && f.same {
            f.why = "this is here already".into();
        }
        if f.ok() && !self.books.has(f.money) {
            f.why = self.too_dear(f.money);
        }
        f
    }
    pub(super) fn too_dear(&self, much: f32) -> String {
        format!("costs {much:.0}, there is only {:.0}", self.books.money.unwrap_or(0.0))
    }
    /// Ohne nach dem Geld zu fragen
    pub(super) fn placed(&self, s: &Stage, kind: usize, at: Vec2, turn: u32) -> Fit {
        let p = &self.list.parts[kind];
        let Some(cell) = self.grid.corner(at, p.size, turn) else {
            let why = "this is outside of the area".into();
            return Fit { kind, why, at, yaw: yaw_of(turn), turn, ..Fit::default() };
        };
        self.on_cell(s, kind, cell, turn)
    }
    pub(super) fn on_cell(&self, s: &Stage, kind: usize, cell: usize, turn: u32) -> Fit {
        let p = &self.list.parts[kind];
        let (at, yaw) = (self.grid.mid(cell, p.size, turn), yaw_of(turn));
        let mut f = Fit { kind, at, yaw, cell, turn, money: p.desc.cost, ..Fit::default() };
        f.why = self.blocked(s, p, &mut f).unwrap_or_default();
        f
    }
    fn blocked(&self, s: &Stage, p: &Part, f: &mut Fit) -> Option<String> {
        if p.is == PartIs::Wagon {
            let Some((LINKS, r)) = self.grid.at(f.cell) else { return Some("a wagon stands on rails".into()) };
            if !matches!(self.part(s, LINKS, r).is, PartIs::Rail | PartIs::Switch) {
                return Some("a wagon stands on rails".into());
            }
            f.turn = s.tables[LINKS].u(TURN)[r];
            f.yaw = yaw_of(f.turn);
            let taken = self.rails.held.get(r).is_some_and(|h| *h > 0);
            return taken.then(|| "another wagon is here".into());
        }
        let cells: Vec<usize> = self.grid.foot(f.cell, p.size, f.turn).collect();
        for c in &cells {
            let Some((table, r)) = self.grid.at(*c) else { continue };
            let o = self.part(s, table, r);
            let t = &s.tables[table];
            if !p.swaps(o) || t.u(CELL)[r] as usize != f.cell || p.size[0] != p.size[1] && t.u(TURN)[r] != f.turn {
                return Some(format!("{} is in the way", article(&o.name)));
            }
            f.same = t.u(KIND)[r] as usize == f.kind && t.u(TURN)[r] == f.turn;
            if !f.takes.contains(&(table, r)) {
                f.takes.push((table, r));
                f.money -= o.desc.cost * self.refund;
            }
        }
        let g = &s.tables[CELLS];
        let soil = self.soil(s, p, f.cell, f.turn);
        let deep = |c: &u32| g.f(WATER)[*c as usize] > 0.1;
        if soil.iter().any(|c| g.f(STEEP)[*c as usize] > self.slope) {
            return Some("the ground is too steep".into());
        }
        if p.desc.wet {
            let shore = self.grid.rim(f.cell, p.size, f.turn).into_iter().map(|c| self.grid.g.mid(c.0));
            if !soil.iter().any(deep) && !shore.map(|p| s.ground.at(p.x, p.y) as u32).any(|c| deep(&c)) {
                return Some(format!("{} needs water", article(&p.name)));
            }
        } else if soil.iter().any(deep) {
            return Some("there is water".into());
        }
        let ore = |d: &(usize, usize)| soil.iter().map(|c| g.f(d.1)[*c as usize]).sum::<f32>() >= 1.0;
        if !p.digs.is_empty() && !p.digs.iter().any(ore) {
            let all: Vec<&str> = p.digs.iter().map(|d| &self.list.goods[d.0][..]).collect();
            return Some(format!("there is no {} in the ground here", all.join(" or ")));
        }
        if p.recipes.len() > 1 && !p.digs.is_empty() {
            f.recipe = self.richest(s, p, &soil);
        }
        if p.is == PartIs::Pipe { self.mixes(s, p, f) } else { None }
    }
    /// Rezept plus eins für das, wovon hier am meisten im Boden liegt
    fn richest(&self, s: &Stage, p: &Part, soil: &[u32]) -> u32 {
        let much = |d: &(usize, usize)| soil.iter().map(|c| s.tables[CELLS].f(d.1)[*c as usize]).sum::<f32>();
        let best = p.digs.iter().max_by(|a, b| much(a).total_cmp(&much(b)));
        let makes = |c: &&usize| best.is_some_and(|d| self.list.recipes[**c].makes.iter().any(|m| m.0 == d.0));
        p.recipes.iter().find(makes).map_or(0, |c| *c as u32 + 1)
    }
    /// Verbindet dieses Rohr zwei, in denen Verschiedenes ist?
    fn mixes(&self, s: &Stage, p: &Part, f: &Fit) -> Option<String> {
        let t = &s.tables[LINKS];
        let mut good = 0;
        for (c, _) in self.grid.rim(f.cell, p.size, f.turn) {
            let Some((LINKS, r)) = self.grid.at(c) else { continue };
            if self.part(s, LINKS, r).is != PartIs::Pipe || t.u(GOOD)[r] == 0 {
                continue;
            }
            if good != 0 && good != t.u(GOOD)[r] {
                let name = |g: u32| &self.list.goods[g as usize - 1];
                return Some(format!("this would mix {} and {}", name(good), name(t.u(GOOD)[r])));
            }
            good = t.u(GOOD)[r];
        }
        None
    }
    /// Eine Linie: Bänder, Rohre und Schienen Feld für Feld, Masten so weit auseinander, wie die Leitung reicht
    pub fn try_run(&self, s: &Stage, kind: usize, points: &[Vec2]) -> Trial {
        let p = &self.list.parts[kind];
        let mut t = Trial::default();
        if points.len() < 2 || !points.iter().all(|p| p.is_finite()) || !p.is.is_line() {
            t.why = "a line needs at least two points, and a belt, pipe, rail or pole".into();
            return t;
        }
        let mut all = self.grid.run(points);
        if p.is == PartIs::Pole {
            let (last, far) = (all.last().copied(), p.desc.far() as usize);
            all = all.into_iter().step_by(far).collect();
            all.extend(last.filter(|l| all.last() != Some(l)));
        }
        let n = all.len();
        for (k, (cell, dir)) in all.into_iter().enumerate() {
            let turn = if matches!(p.is, PartIs::Belt | PartIs::Rail) { dir } else { 0 };
            let there = self.grid.at(cell).map(|(table, r)| (table, r, self.part(s, table, r)));
            // Ein Ende auf einem Band, das schon da ist, oder in einer Maschine: Dort soll es anschließen
            let end = (k == 0 || k == n - 1) && n > 1;
            if end
                && there.as_ref().is_some_and(|o| o.2.is != PartIs::Pole && !(o.2.is == p.is && self.along(s, o, turn)))
            {
                continue;
            }
            let mut f = self.on_cell(s, kind, cell, turn);
            if let Some(o) = there.filter(|o| f.ok() && o.2.is != p.is && o.2.is != PartIs::Pole) {
                f.why = format!("{} is in the way", article(&o.2.name));
            } else if f.ok() && !f.same && f.takes.iter().any(|o| s.tables[o.0].u(TURN)[o.1] & 1 != turn & 1) {
                f.why = format!("it would cross {}, use a tunnel", article(&p.name));
            }
            if p.is == PartIs::Pole && !f.ok() && !end {
                continue;
            }
            if !f.same {
                t.parts.push(f);
            }
        }
        if t.parts.is_empty() {
            t.why = "this is here already".into();
        }
        if let Some(f) = t.parts.iter().find(|f| !f.ok()) {
            t.why = f.why.clone();
        }
        self.add_up(&mut t);
        t
    }
    /// Läuft das Vorhandene schon in dieser Richtung?
    fn along(&self, s: &Stage, o: &(usize, usize, &Part), turn: u32) -> bool {
        s.tables[o.0].u(TURN)[o.1] & 1 == turn & 1
    }
    pub(super) fn add_up(&self, t: &mut Trial) {
        t.money = t.parts.iter().filter(|f| f.ok()).map(|f| f.money).sum();
        if t.ok() && t.money > 0.0 && !self.books.has(t.money) {
            t.why = self.too_dear(t.money);
        }
    }
}

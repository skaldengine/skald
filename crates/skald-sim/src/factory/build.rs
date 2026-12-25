//! Bauen, abreißen, einstellen. Alles geht durch [`Factory::exchange`]: Etwas verschwindet, etwas anderes kommt.
use super::{
    undo::{Kept, Step},
    *,
};
use crate::{
    desc::PartIs,
    table::{Data, Id},
};
use anyhow::{Result, bail, ensure};
use glam::Vec2;
use std::collections::HashMap;

impl Factory {
    pub fn build(&mut self, s: &mut Stage, kind: usize, at: Vec2, yaw: f32) -> Result<(usize, Id)> {
        self.fresh(s);
        let f = self.fits(s, kind, at, yaw);
        ensure!(f.ok(), "{}", f.why);
        let (table, cell) = (self.list.parts[kind].table, f.cell as u32);
        self.put_all(s, vec![f]);
        let t = &s.tables[table];
        // Das neueste steht nicht immer hinten, aber immer auf diesem Feld
        let here = |r: &usize| t.u(CELL)[*r] == cell && t.u(KIND)[*r] == kind as u32;
        let Some(r) = t.each().find(here) else { bail!("there are too many parts") };
        Ok((table, t.id(r)))
    }
    /// Alles auf einmal, als ein Schritt. Gibt zurück, wie vieles es war
    pub(super) fn put_all(&mut self, s: &mut Stage, fits: Vec<Fit>) -> usize {
        let money = fits.iter().map(|f| f.money).sum();
        let mut out: Vec<Kept> = vec![];
        for f in &fits {
            out.extend(f.takes.iter().map(|(t, r)| self.kept(s, *t, *r)));
        }
        out.sort_unstable_by_key(|k| (k.cell, k.part));
        out.dedup();
        let one = |f: &Fit| Kept {
            part: f.kind as u32,
            cell: f.cell as u32,
            turn: f.turn,
            recipe: f.recipe,
            // Ein besseres Teil behält, was am alten eingestellt war
            only: match f.takes.first() {
                Some((t, r)) if f.only == 0 => s.tables[*t].u(ONLY)[*r],
                _ => f.only,
            },
        };
        let put: Vec<Kept> = fits.iter().map(one).collect();
        let n = put.len();
        self.change(s, out, put, money, "built");
        n
    }
    fn change(&mut self, s: &mut Stage, out: Vec<Kept>, put: Vec<Kept>, money: f32, what: &str) {
        let first = put.first().or(out.first()).copied();
        let more = self.exchange(s, &out, &put);
        self.books.pay(money);
        let took = [out, more].concat();
        let many = took.len().max(put.len()) as f32;
        self.undo.add(Step::Swap { took, put, money });
        self.fresh(s);
        if let Some(k) = first {
            let table = self.list.parts[k.part as usize].table;
            let here = self.grid.at(k.cell as usize).filter(|h| h.0 == table);
            let p = self.grid.mid(k.cell as usize, self.list.parts[k.part as usize].size, k.turn);
            let id = here.map(|h| s.tables[h.0].id(h.1)).unwrap_or_default();
            self.events.push(Happening { name: what.into(), table, id, x: p.x, z: p.y, count: many });
        }
    }
    pub fn demolish(&mut self, s: &mut Stage, table: usize, id: Id) -> Result<()> {
        self.fresh(s);
        let row = s.tables.get(table).filter(|_| (BELTS..=WAGONS).contains(&table)).and_then(|t| t.at(id));
        let Some(r) = row else { bail!("this part is gone") };
        self.take_all(s, vec![(table, r)]);
        Ok(())
    }
    /// Was auf diesem Feld steht, zuerst der Wagen
    pub fn find(&self, s: &Stage, at: Vec2) -> Option<(usize, usize)> {
        if !self.grid.g.inside(at) {
            return None;
        }
        let cell = self.grid.g.at(at.x, at.y);
        let t = &s.tables[WAGONS];
        let wagon = t.each().find(|r| t.u(CELL)[*r] as usize == cell).map(|r| (WAGONS, r));
        wagon.or_else(|| self.grid.at(cell))
    }
    /// Alles, dessen Mitte in dieser Fläche liegt
    pub fn within(&self, s: &Stage, area: &[Vec2]) -> Vec<(usize, usize)> {
        let all = (BELTS..=WAGONS).flat_map(|t| s.tables[t].each().map(move |r| (t, r)));
        let at = |(t, r): &(usize, usize)| Vec2::new(s.tables[*t].f(X)[*r], s.tables[*t].f(Z)[*r]);
        all.filter(|h| crate::town::undo::inside(area, at(h))).collect()
    }
    /// Alles in dieser Fläche abreißen
    pub fn clear(&mut self, s: &mut Stage, area: &[Vec2]) -> usize {
        self.fresh(s);
        let all = self.within(s, area);
        let n = all.len();
        if n > 0 {
            self.take_all(s, all);
        }
        n
    }
    fn take_all(&mut self, s: &mut Stage, all: Vec<(usize, usize)>) {
        let money: f32 = all.iter().map(|(t, r)| self.part(s, *t, *r).desc.cost).sum();
        let out = all.iter().map(|(t, r)| self.kept(s, *t, *r)).collect();
        self.change(s, out, vec![], -money * self.refund, "demolished");
    }
    pub fn run(&mut self, s: &mut Stage, kind: usize, points: &[Vec2]) -> Result<usize> {
        self.fresh(s);
        let t = self.try_run(s, kind, points);
        ensure!(t.ok(), "{}", t.why);
        Ok(self.put_all(s, t.parts.into_iter().filter(Fit::ok).collect()))
    }
    /// Rezept und Ware einstellen. Was fehlt, bleibt, wie es ist. Ein leerer Name nimmt es weg
    pub fn tune(
        &mut self,
        s: &mut Stage,
        table: usize,
        id: Id,
        recipe: Option<&str>,
        only: Option<&str>,
    ) -> Result<()> {
        self.fresh(s);
        let row = s.tables.get(table).filter(|_| (BELTS..=WAGONS).contains(&table)).and_then(|t| t.at(id));
        let Some(r) = row else { bail!("this part is gone") };
        let (p, old) = (self.part(s, table, r), self.kept(s, table, r));
        let mut now = [old.recipe, old.only];
        if let Some(n) = recipe.filter(|n| !n.is_empty()) {
            let k = p.recipes.iter().find(|k| self.list.recipes[**k].name == n);
            let Some(k) = k else { bail!("a {} has no recipe '{n}'", p.name) };
            now[0] = *k as u32 + 1;
        } else if recipe.is_some() {
            now[0] = 0;
        }
        if let Some(n) = only {
            let one = table != LINKS || p.is == PartIs::Pipe;
            ensure!(
                one && !matches!(p.is, PartIs::Belt | PartIs::Tunnel | PartIs::Machine),
                "a {} takes everything it can",
                p.name
            );
            now[1] = match self.list.good(n) {
                Some(g) => g as u32 + 1,
                None if n.is_empty() => 0,
                None => bail!("there is no [goods.{n}]"),
            };
        }
        if now != [old.recipe, old.only] {
            if table != WAGONS {
                // Ein Wagen ist beim Zurücknehmen längst woanders
                self.undo.add(Step::Tune { table: table as u32, cell: old.cell, was: [old.recipe, old.only], now });
            }
            self.set_up(s, table, r, now[0], now[1]);
        }
        Ok(())
    }
    /// Mit einem anderen Rezept fängt eine Maschine leer an
    pub(super) fn set_up(&mut self, s: &mut Stage, table: usize, r: usize, recipe: u32, only: u32) {
        let t = &mut s.tables[table];
        if table == MACHINES && t.u(RECIPE)[r] != recipe {
            t.u_mut(RECIPE)[r] = recipe;
            t.f_mut(WORK)[r] = -1.0;
            t.u_mut(MISSING)[r] = 0;
            (0..self.list.goods.len()).for_each(|g| t.u_mut(STOCK + g)[r] = 0);
            [BUSY, LACK, FULL].iter().for_each(|c| t.f_mut(*c)[r] = 0.0);
        }
        t.u_mut(ONLY)[r] = only;
        if table == LINKS && self.part(s, table, r).is == PartIs::Pipe {
            // Das ganze Netz wird geleert und nimmt danach nur noch dieses
            let t = &mut s.tables[LINKS];
            let net = t.u(NET)[r];
            for o in (0..t.rows()).filter(|o| net > 0 && t.is_live(*o) && t.u(NET)[*o] == net).collect::<Vec<_>>() {
                (t.u_mut(GOOD)[o], t.u_mut(AMOUNT)[o]) = (only, 0);
            }
            self.stale |= bit(LINKS);
            self.fresh(s);
        }
    }
    /// Was in `out` steht, verschwindet, was in `put` steht, kommt. Steht danach auf demselben Feld etwas in derselben
    /// Tabelle, behält es seinen Inhalt. Zurück kommen Wagen, die ihre Schiene verloren
    pub(super) fn exchange(&mut self, s: &mut Stage, out: &[Kept], put: &[Kept]) -> Vec<Kept> {
        let mut inside: HashMap<(usize, u32), Vec<u32>> = HashMap::new();
        for k in out {
            let p = &self.list.parts[k.part as usize];
            let table = p.table;
            let t = &mut s.tables[table];
            let row = if table == WAGONS {
                // Er ist längst woanders: einer dieser Art, am liebsten der auf diesem Feld
                let mine = |r: &usize| t.u(KIND)[*r] == k.part;
                let here = t.each().filter(mine).find(|r| t.u(CELL)[*r] == k.cell);
                here.or_else(|| t.each().find(mine))
            } else {
                self.grid.at(k.cell as usize).filter(|h| h.0 == table).map(|h| h.1)
            };
            let Some(r) = row else { continue };
            if table != WAGONS {
                let bits = |c: &crate::table::Column| match &c.data {
                    Data::F(v) => v[r].to_bits(),
                    Data::U(v) => v[r],
                };
                inside.insert((table, k.cell), t.cols.iter().map(bits).collect());
                for c in self.grid.foot(k.cell as usize, p.size, k.turn) {
                    self.grid.set(c, None);
                }
            }
            t.remove(r);
        }
        let mut order: Vec<&Kept> = put.iter().collect();
        order.sort_by_key(|k| self.list.parts[k.part as usize].table == WAGONS);
        for k in order {
            self.raise(s, k, inside.get(&(self.list.parts[k.part as usize].table, k.cell)));
        }
        for k in out.iter().chain(put) {
            self.stale |= bit(self.list.parts[k.part as usize].table);
        }
        let lost = self.strand(s);
        if !lost.is_empty() {
            self.stale |= bit(WAGONS);
        }
        lost
    }
    /// Ein Teil hinstellen, wenn dort nichts steht
    fn raise(&mut self, s: &mut Stage, k: &Kept, old: Option<&Vec<u32>>) {
        let p = &self.list.parts[k.part as usize];
        let (cell, table) = (k.cell as usize, p.table);
        let free = if table == WAGONS {
            let t = &s.tables[WAGONS];
            self.grid.at(cell).is_some_and(|h| h.0 == LINKS) && !t.each().any(|r| t.u(CELL)[r] == k.cell)
        } else {
            self.grid.foot(cell, p.size, k.turn).all(|c| self.grid.at(c).is_none())
        };
        let Some(id) = free.then(|| s.tables[table].spawn()).flatten() else { return };
        let (t, r) = (&mut s.tables[table], id.row());
        let was = old.map_or(0, |o| if table == MACHINES { o[RECIPE] } else { 0 });
        let recipe = match p.recipes[..] {
            _ if k.recipe > 0 => k.recipe,
            _ if p.recipes.contains(&(was as usize).wrapping_sub(1)) => was,
            [one] => one as u32 + 1,
            _ => 0,
        };
        if let Some(old) = old {
            // Zutaten für ein anderes Rezept nützen nichts
            let same = was == recipe || table != MACHINES;
            for (c, v) in t.cols.iter_mut().zip(old).skip(ONLY + 1).filter(|_| same) {
                match &mut c.data {
                    Data::F(x) => x[r] = f32::from_bits(*v),
                    Data::U(x) => x[r] = *v,
                }
            }
        }
        if table == MACHINES {
            t.u_mut(RECIPE)[r] = recipe;
        }
        (t.u_mut(KIND)[r], t.u_mut(CELL)[r], t.u_mut(TURN)[r], t.u_mut(ONLY)[r]) = (k.part, k.cell, k.turn, k.only);
        if table == WAGONS {
            (t.u_mut(WAS)[r], t.u_mut(WAS_BACK)[r]) = (k.cell, (k.turn + 2) & 3);
        }
        if table == LINKS && k.only > 0 && t.u(GOOD)[r] == 0 {
            t.u_mut(GOOD)[r] = k.only;
        }
        t.put(r, self.grid.mid(cell, p.size, k.turn), yaw_of(k.turn));
        if table != WAGONS {
            let cells = self.grid.foot(cell, p.size, k.turn);
            cells.for_each(|c| self.grid.set(c, Some((table, r))));
        }
    }
    /// Wagen ohne Schiene gehen mit ihr
    fn strand(&mut self, s: &mut Stage) -> Vec<Kept> {
        let t = &s.tables[WAGONS];
        let rail = |r: &usize| {
            let h = self.grid.at(t.u(CELL)[*r] as usize).filter(|h| h.0 == LINKS);
            h.is_some_and(|h| matches!(self.part(s, LINKS, h.1).is, PartIs::Rail | PartIs::Switch))
        };
        let lost: Vec<usize> = t.each().filter(|r| !rail(r)).collect();
        let out = lost.iter().map(|r| self.kept(s, WAGONS, *r)).collect();
        lost.iter().for_each(|r| s.tables[WAGONS].remove(*r));
        out
    }
}

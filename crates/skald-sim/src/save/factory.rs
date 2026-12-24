//! Was von einer Fabrik nicht in Spalten steht, und wie sie nach dem Laden weiterläuft: Nummern von Waren und Teilen
//! dürfen heute andere sein.
use crate::{
    Factory,
    factory::{
        Books,
        col::*,
        on,
        undo::{Log, Renumber},
    },
    rule::Stage,
    table::{X, Z},
};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
pub(super) struct FactoryHead {
    parts: Vec<String>,
    recipes: Vec<String>,
    goods: Vec<String>,
    /// Ecke, Kantenlänge und Breite des Rasters
    grid: ([f32; 2], f32, usize, usize),
    books: Books,
    #[serde(default)]
    undo: Log,
}
fn number<'a>(old: &[String], now: impl Iterator<Item = &'a String>) -> Vec<Option<u32>> {
    let now: Vec<&String> = now.collect();
    old.iter().map(|n| now.iter().position(|x| *x == n).map(|k| k as u32)).collect()
}
impl FactoryHead {
    pub fn of(f: &Factory) -> Self {
        let g = f.grid.g;
        Self {
            parts: f.list.parts.iter().map(|p| p.name.clone()).collect(),
            recipes: f.list.recipes.iter().map(|r| r.name.clone()).collect(),
            goods: f.list.goods.clone(),
            grid: (g.from.into(), g.cell, g.w, g.h),
            books: f.books.clone(),
            undo: f.undo.clone(),
        }
    }
    /// Was es nicht mehr gibt, kommt nach `lost`
    pub fn enter(mut self, f: &mut Factory, s: &mut Stage, lost: &mut Vec<String>) {
        let l = &f.list;
        for g in self.goods.iter().filter(|g| l.good(g).is_none()) {
            lost.push(format!("everything of '{g}': there is no [goods.{g}] any more"));
        }
        let now = Renumber {
            parts: number(&self.parts, l.parts.iter().map(|p| &p.name)),
            recipes: number(&self.recipes, l.recipes.iter().map(|r| &r.name)),
            goods: number(&self.goods, l.goods.iter()),
        };
        let old: Vec<Option<usize>> = l.goods.iter().map(|g| self.goods.iter().position(|o| o == g)).collect();
        // Ob in dieser Fabrik gerechnet wird, sagt die Datei von heute
        let money = f.books.money.and(self.books.money).or(f.books.money);
        f.books = self.books.sorted(&old);
        f.books.money = money;
        if self.goods != l.goods {
            rename(s, &now.goods);
        }
        let g = f.grid.g;
        let same = self.grid == (g.from.into(), g.cell, g.w, g.h);
        if self.grid.1 != g.cell {
            (BELTS..=WAGONS).for_each(|t| s.tables[t].restore(vec![], vec![], vec![]));
            lost.push("the whole factory: [factory] has another cell than back then".into());
        }
        place(f, s, same, lost);
        f.undo = if same && self.undo.sorted(&now) { self.undo } else { Log::default() };
        f.spoil();
        f.fresh(s);
    }
}
/// Alle Spalten, in denen Waren als Nummern stehen
fn rename(s: &mut Stage, goods: &[Option<u32>]) {
    let next = |v: u32| Renumber::next(goods, v).unwrap_or(0);
    let t = &mut s.tables[BELTS];
    t.u_mut(LOAD).iter_mut().for_each(|l| *l = (0..4).map(|k| next(on(*l, k)) << (8 * k)).sum());
    let all = [(BELTS, ONLY), (ARMS, ONLY), (ARMS, HAND), (MACHINES, ONLY), (MACHINES, MISSING)];
    let more = [(LINKS, ONLY), (LINKS, GOOD), (WAGONS, ONLY), (WAGONS, GOOD)];
    for (table, c) in all.into_iter().chain(more) {
        s.tables[table].u_mut(c).iter_mut().for_each(|v| *v = next(*v));
    }
    // Leere Hände und Wagen ohne Ware
    for table in [LINKS, WAGONS] {
        let t = &mut s.tables[table];
        (0..t.rows()).filter(|r| t.u(GOOD)[*r] == 0).collect::<Vec<_>>().iter().for_each(|r| t.u_mut(AMOUNT)[*r] = 0);
    }
}
/// Jedes Teil auf sein Feld. Was heute größer ist, etwas anderes tut oder außerhalb liegt, muss weichen
fn place(f: &mut Factory, s: &mut Stage, same: bool, lost: &mut Vec<String>) {
    let mut gone: BTreeMap<String, usize> = BTreeMap::new();
    f.grid.clear();
    for table in BELTS..=WAGONS {
        for r in s.tables[table].each().collect::<Vec<_>>() {
            let t = &mut s.tables[table];
            let p = &f.list.parts[t.u(KIND)[r] as usize];
            let turn = t.u(TURN)[r] & 3;
            let at = Vec2::new(t.f(X)[r], t.f(Z)[r]);
            let free = |c: &usize| f.grid.foot(*c, p.size, turn).all(|c| f.grid.at(c).is_none());
            let cell = f.grid.corner(at, p.size, turn).filter(|c| p.table == table && (table == WAGONS || free(c)));
            let Some(cell) = cell else {
                *gone.entry(p.name.clone()).or_default() += 1;
                t.remove(r);
                continue;
            };
            if !same {
                t.u_mut(CELL)[r] = cell as u32;
                if table == WAGONS {
                    (t.u_mut(WAS)[r], t.u_mut(WAS_BACK)[r]) = (cell as u32, (turn + 2) & 3);
                }
            }
            if table == MACHINES {
                if t.u(RECIPE)[r] == 0 {
                    t.f_mut(WORK)[r] = -1.0;
                }
                if p.is != crate::desc::PartIs::Machine {
                    let all = (0..f.list.goods.len()).map(|g| t.u(STOCK + g)[r]).sum();
                    t.u_mut(MADE)[r] = all;
                }
            }
            if table != WAGONS {
                for c in f.grid.foot(cell, p.size, turn) {
                    f.grid.set(c, Some((table, r)));
                }
            }
        }
    }
    for (n, k) in gone {
        lost.push(format!("{k} of '{n}': [part.{n}] or the area is not what it was, there is no room for them"));
    }
}

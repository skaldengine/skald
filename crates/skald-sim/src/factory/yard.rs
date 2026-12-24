//! Was in Maschinen und Lagern liegt: Wer braucht etwas, wer gibt etwas her. Greifer, Bänder, Rohre und Wagen fragen
//! alle hier.
use super::{Books, List, col::*};
use crate::{desc::PartIs, table::Table};

pub struct Yard<'a> {
    pub list: &'a List,
    pub m: &'a mut Table,
    pub books: &'a mut Books,
}
/// So viel hält eine Maschine von einer Zutat bereit, die sie `n`-mal braucht
pub fn buffer(n: u32) -> u32 {
    n * 2 + 2
}
/// Mehr nimmt ein Ausgang nicht an, bis er verkauft ist
const DOOR: u32 = 1000;

impl Yard<'_> {
    fn part(&self, r: usize) -> &super::Part {
        &self.list.parts[self.m.u(KIND)[r] as usize]
    }
    pub fn stock(&self, r: usize, g: usize) -> u32 {
        self.m.u(STOCK + g)[r]
    }
    pub fn recipe(&self, r: usize) -> Option<&super::Recipe> {
        self.list.recipes.get((self.m.u(RECIPE)[r] as usize).checked_sub(1)?)
    }
    /// Ist hier Platz für ein Stück davon?
    pub fn wants(&self, r: usize, g: usize) -> bool {
        self.room(r, g) > 0
    }
    pub fn room(&self, r: usize, g: usize) -> u32 {
        let p = self.part(r);
        let only = self.m.u(ONLY)[r];
        if p.is != PartIs::Machine && only != 0 && only != g as u32 + 1 {
            return 0;
        }
        match p.is {
            PartIs::Machine => {
                let need = self.recipe(r).and_then(|c| c.from.iter().find(|f| f.0 == g));
                need.map_or(0, |n| buffer(n.1).saturating_sub(self.stock(r, g)))
            }
            PartIs::Store if p.buys_any() => 0,
            PartIs::Store if p.sells_any() => {
                if p.sells[g] > 0.0 {
                    DOOR.saturating_sub(self.stock(r, g))
                } else {
                    0
                }
            }
            PartIs::Store | PartIs::Load => p.desc.holds.saturating_sub(self.m.u(MADE)[r]),
            _ => 0,
        }
    }
    /// Ein Stück hinein
    pub fn bring(&mut self, r: usize, g: usize) {
        self.add(r, g, 1);
    }
    pub fn add(&mut self, r: usize, g: usize, n: u32) {
        self.m.u_mut(STOCK + g)[r] += n;
        if self.part(r).is != PartIs::Machine {
            self.m.u_mut(MADE)[r] += n;
        }
    }
    /// Höchstens so viele heraus
    pub fn draw(&mut self, r: usize, g: usize, n: u32) -> u32 {
        let have = &mut self.m.u_mut(STOCK + g)[r];
        let n = n.min(*have);
        *have -= n;
        if self.part(r).is != PartIs::Machine {
            self.m.u_mut(MADE)[r] -= n;
        }
        n
    }
    /// Gibt dieses hier die Ware her?
    pub fn gives(&self, r: usize, g: usize) -> bool {
        let p = self.part(r);
        if self.list.flows[g] {
            return false;
        }
        match p.is {
            PartIs::Machine => {
                let Some(c) = self.recipe(r).filter(|c| c.makes.iter().any(|m| m.0 == g)) else { return false };
                // Was es selbst wieder braucht, behält es
                let own = c.from.iter().find(|f| f.0 == g).map_or(0, |f| f.1);
                self.stock(r, g) > own
            }
            PartIs::Store if p.buys_any() => p.buys[g] > 0.0 && self.books.has(p.buys[g]) && self.is_only(r, g),
            PartIs::Store if p.sells_any() => false,
            PartIs::Store | PartIs::Unload => self.stock(r, g) > 0,
            _ => false,
        }
    }
    fn is_only(&self, r: usize, g: usize) -> bool {
        [0, g as u32 + 1].contains(&self.m.u(ONLY)[r])
    }
    /// Eine Ware, die es hergibt und die jemand möchte. `from`: Damit fängt die Suche an, sonst käme immer dieselbe
    pub fn offer(&self, r: usize, from: usize, good: impl Fn(usize) -> bool) -> Option<usize> {
        let one = |g: &usize| self.gives(r, *g) && good(*g);
        if let (PartIs::Machine, Some(c)) = (self.part(r).is, self.recipe(r)) {
            let n = c.makes.len();
            return (0..n).map(|k| c.makes[(from + k) % n].0).find(one);
        }
        let n = self.list.goods.len();
        (0..n).map(|k| (from + k) % n).find(one)
    }
    /// Ein Stück heraus, das es laut [`Yard::offer`] gibt
    pub fn fetch(&mut self, r: usize, g: usize) {
        let price = self.part(r).buys[g];
        if price > 0.0 {
            self.books.buy(g, price);
        } else {
            self.draw(r, g, 1);
        }
    }
}

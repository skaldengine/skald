//! Was sich zurücknehmen lässt. Jeder Schritt sagt nur, was verschwand und was dafür kam: Zurück geht es, indem beides
//! die Plätze tauscht.
use super::{Factory, col::*};
use crate::rule::Stage;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const MOST: usize = 200;

/// Ein Teil ohne seinen Inhalt. Im Text fünf Zahlen
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "[u32; 5]", into = "[u32; 5]")]
pub struct Kept {
    pub part: u32,
    pub cell: u32,
    pub turn: u32,
    /// Rezept und Ware, je plus eins
    pub recipe: u32,
    pub only: u32,
}
impl From<[u32; 5]> for Kept {
    fn from([part, cell, turn, recipe, only]: [u32; 5]) -> Self {
        Self { part, cell, turn: turn & 3, recipe, only }
    }
}
impl From<Kept> for [u32; 5] {
    fn from(k: Kept) -> Self {
        [k.part, k.cell, k.turn, k.recipe, k.only]
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Swap {
        took: Vec<Kept>,
        put: Vec<Kept>,
        /// So viel hat es gekostet, unter null = es kam etwas heraus
        money: f32,
    },
    /// Rezept und Ware einer Maschine, vorher und nachher
    Tune { table: u32, cell: u32, was: [u32; 2], now: [u32; 2] },
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Log {
    pub(super) done: VecDeque<Step>,
    pub(super) undone: Vec<Step>,
}
impl Log {
    pub(super) fn add(&mut self, st: Step) {
        self.done.push_back(st);
        self.undone.clear();
        if self.done.len() > MOST {
            self.done.pop_front();
        }
    }
    pub fn len(&self) -> (usize, usize) {
        (self.done.len(), self.undone.len())
    }
    pub fn is_empty(&self) -> bool {
        self.len() == (0, 0)
    }
    /// Nach dem Laden: zu jeder alten Nummer die heutige. `false`: Etwas darin gibt es nicht mehr
    pub(crate) fn sorted(&mut self, now: &Renumber) -> bool {
        let one = |st: &mut Step| match st {
            Step::Swap { took, put, .. } => took.iter_mut().chain(put).all(|k| now.kept(k).is_some()),
            Step::Tune { was, now: new, .. } => [was, new].into_iter().all(|v| now.tuned(v).is_some()),
        };
        self.done.iter_mut().chain(&mut self.undone).all(one)
    }
}
/// Alte Nummern von Teilen, Rezepten und Waren und die von heute
#[derive(Debug, Default)]
pub(crate) struct Renumber {
    pub parts: Vec<Option<u32>>,
    pub recipes: Vec<Option<u32>>,
    pub goods: Vec<Option<u32>>,
}
impl Renumber {
    /// Plus eins hinein und plus eins heraus, 0 bleibt
    pub fn next(all: &[Option<u32>], v: u32) -> Option<u32> {
        if v == 0 { Some(0) } else { all.get(v as usize - 1).copied().flatten().map(|v| v + 1) }
    }
    fn tuned(&self, v: &mut [u32; 2]) -> Option<()> {
        *v = [Self::next(&self.recipes, v[0])?, Self::next(&self.goods, v[1])?];
        Some(())
    }
    fn kept(&self, k: &mut Kept) -> Option<()> {
        k.part = self.parts.get(k.part as usize).copied().flatten()?;
        let mut v = [k.recipe, k.only];
        self.tuned(&mut v)?;
        [k.recipe, k.only] = v;
        Some(())
    }
}
impl Factory {
    pub fn undo(&mut self, s: &mut Stage) -> Result<bool> {
        let Some(st) = self.undo.done.pop_back() else { return Ok(false) };
        match self.turn(s, st.clone(), true) {
            Ok(st) => self.undo.undone.push(st),
            Err(e) => {
                // Geld kann wiederkommen: Der Schritt bleibt, wo er war
                self.undo.done.push_back(st);
                return Err(e);
            }
        }
        Ok(true)
    }
    pub fn redo(&mut self, s: &mut Stage) -> Result<bool> {
        let Some(st) = self.undo.undone.pop() else { return Ok(false) };
        match self.turn(s, st.clone(), false) {
            Ok(st) => self.undo.done.push_back(st),
            Err(e) => {
                self.undo.undone.push(st);
                return Err(e);
            }
        }
        Ok(true)
    }
    fn turn(&mut self, s: &mut Stage, st: Step, back: bool) -> Result<Step> {
        self.fresh(s);
        match st {
            Step::Swap { took, put, money } => {
                let price = if back { -money } else { money };
                ensure!(price <= 0.0 || self.books.has(price), "{}", self.too_dear(price));
                let (out, into) = if back { (&put, &took) } else { (&took, &put) };
                self.exchange(s, out, into);
                self.books.pay(price);
                self.fresh(s);
                Ok(Step::Swap { took, put, money })
            }
            Step::Tune { table, cell, was, now } => {
                let [recipe, only] = if back { was } else { now };
                let row = self.grid.at(cell as usize).filter(|h| h.0 == table as usize);
                if let Some((table, r)) = row {
                    self.set_up(s, table, r, recipe, only);
                }
                Ok(Step::Tune { table, cell, was, now })
            }
        }
    }
    /// Was hier steht, ohne seinen Inhalt
    pub(super) fn kept(&self, s: &Stage, table: usize, r: usize) -> Kept {
        let t = &s.tables[table];
        Kept {
            part: t.u(KIND)[r],
            cell: t.u(CELL)[r],
            turn: t.u(TURN)[r],
            recipe: if table == MACHINES { t.u(RECIPE)[r] } else { 0 },
            only: t.u(ONLY)[r],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_find_their_new_numbers() {
        let k = Kept { part: 1, cell: 9, turn: 2, recipe: 1, only: 0 };
        let mut l = Log::default();
        l.add(Step::Swap { took: vec![], put: vec![k], money: 5.0 });
        l.add(Step::Tune { table: 3, cell: 9, was: [1, 0], now: [0, 2] });
        let text = serde_json::to_string(&l).unwrap();
        assert!(text.contains("[[1,9,2,1,0]]"), "{text}");
        assert_eq!(serde_json::from_str::<Log>(&text).unwrap(), l);
        let now = Renumber { parts: vec![None, Some(0)], recipes: vec![Some(4)], goods: vec![Some(0), Some(7)] };
        assert!(l.clone().sorted(&now));
        l.sorted(&now);
        assert_eq!(l.done[0], Step::Swap { took: vec![], put: vec![Kept { part: 0, recipe: 5, ..k }], money: 5.0 });
        assert_eq!(l.done[1], Step::Tune { table: 3, cell: 9, was: [5, 0], now: [0, 8] });
        assert!(!l.sorted(&Renumber::default()));
    }
}

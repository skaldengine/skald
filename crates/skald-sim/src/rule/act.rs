//! Geschehen lassen, was eine Regel ergeben hat: erst die eigenen Werte, dann alles, was andere betrifft, in der
//! Reihenfolge der Zeilen.
use super::{Birth, CELLS, CHUNK, Part, Remove, Rule, Stage};
use crate::{
    chance::Dice,
    table::{Data, Id, X, Z},
};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use skald_work::chunks;

/// Etwas, das Skripte erfahren
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Happening {
    pub name: String,
    pub table: usize,
    /// 0, wenn es niemandem Bestimmtem geschah
    pub id: Id,
    pub x: f32,
    pub z: f32,
    pub count: f32,
}

impl Rule {
    /// Gibt zurück, wie viele dabei verschwanden und wie viele dazukamen
    pub(super) fn act(&self, s: &mut Stage, parts: Vec<Part>, out: &mut Vec<Happening>) -> (usize, usize) {
        let mut born = 0;
        self.tell(s, &parts, out);
        for (k, (c, _)) in self.set.iter().enumerate() {
            match &mut s.tables[self.table].cols[*c].data {
                Data::F(v) => write(v, &parts, k, f32::from_bits),
                Data::U(v) => write(v, &parts, k, |b| b),
            }
        }
        for p in &parts {
            for (k, (col, _)) in self.add.iter().enumerate() {
                let v = s.tables[CELLS].f_mut(*col);
                p.cell.iter().zip(&p.add[k]).for_each(|(c, x)| v[*c as usize] += x);
            }
            let to = self.claim.map(|c| (&p.claims, c.1)).or(self.to.map(|t| (&p.to, t.1)));
            if let (Some((who, t)), false) = (to, self.give.is_empty()) {
                self.hand(s, p, who, t);
            }
        }
        if let Some(b) = &self.spawn {
            let dice = Dice::new(s.seed, s.now.tick, 0x5AA7 ^ self.table as u32);
            let mut new = vec![];
            parts.iter().for_each(|p| self.bear(s, b, p, dice, &mut new));
            let given: Vec<usize> = b.set.iter().map(|c| c.0).collect();
            s.first_values(b.table, &new, &given);
            born = new.len();
        }
        let gone: usize = match self.remove {
            Remove::No => 0,
            Remove::Me => parts.iter().map(|p| p.rows.len()).sum(),
            Remove::Claimed => parts.iter().map(|p| p.claims.len()).sum(),
        };
        match self.remove {
            Remove::No => {}
            Remove::Me => parts.iter().flat_map(|p| &p.rows).for_each(|r| s.tables[self.table].remove(*r as usize)),
            Remove::Claimed => {
                let Some((_, t)) = self.claim else { return (0, born) };
                parts.iter().flat_map(|p| &p.claims).for_each(|c| s.tables[t].remove(Id(*c).row()));
            }
        }
        (gone, born)
    }
    fn bear(&self, s: &mut Stage, b: &Birth, p: &Part, dice: Dice, new: &mut Vec<u32>) {
        for k in 0..p.rows.len() {
            // Ein Bruchteil kommt mit dieser Wahrscheinlichkeit
            let row = p.rows[k];
            let n = (p.count[k].clamp(0.0, 1e4) + dice.f(row)).floor() as u32;
            for i in 0..n {
                let at = self.place(s, row as usize);
                let t = &mut s.tables[b.table];
                let Some(id) = t.spawn() else { return };
                let (d, r) = (dice.then(i + 1), id.row());
                let wide = |k: u32| d.then(k).range(row, -b.around, b.around);
                // Niemand kommt außerhalb des Bodens zur Welt
                let (g, edge) = (s.ground, Vec2::splat(s.ground.cell * 0.01));
                let at = (Vec2::from(at) + Vec2::new(wide(1), wide(2))).clamp(g.from + edge, g.to() - edge);
                t.put(r, at, d.then(3).range(row, -180.0, 180.0));
                for ((c, _), v) in b.set.iter().zip(&p.born) {
                    match &mut t.cols[*c].data {
                        Data::F(x) => x[r] = f32::from_bits(v[k]),
                        Data::U(x) => x[r] = v[k],
                    }
                }
                new.push(r as u32);
            }
        }
    }
    fn hand(&self, s: &mut Stage, p: &Part, who: &[u32], t: usize) {
        for (k, (col, _)) in self.give.iter().enumerate() {
            for (id, x) in who.iter().zip(&p.give[k]) {
                let Some(r) = s.tables[t].at(Id(*id)) else { continue };
                let c = &mut s.tables[t].cols[*col];
                c.set(r, c.get(r) + x);
            }
        }
    }
    fn place(&self, s: &Stage, row: usize) -> (f32, f32) {
        if self.table == CELLS {
            return s.ground.mid(row).into();
        }
        (s.tables[self.table].f(X)[row], s.tables[self.table].f(Z)[row])
    }
    /// Meldungen, solange noch alle da sind. Mehr als 64 auf einmal werden zu einer mit der Anzahl
    fn tell(&self, s: &Stage, parts: &[Part], out: &mut Vec<Happening>) {
        let Some(name) = &self.event else { return };
        let n: usize = parts.iter().map(|p| p.rows.len()).sum();
        let step = n.div_ceil(64).max(1);
        for r in parts.iter().flat_map(|p| &p.rows).step_by(step) {
            let (x, z) = self.place(s, *r as usize);
            let id = if self.table == CELLS { Id::NONE } else { s.tables[self.table].id(*r as usize) };
            out.push(Happening { name: name.clone(), table: self.table, id, x, z, count: step as f32 });
        }
    }
}
/// Die Zeilen eines Stücks liegen alle in demselben Abschnitt der Spalte: Alle Abschnitte zugleich
fn write<T: Copy + Send>(col: &mut [T], parts: &[Part], k: usize, f: impl Fn(u32) -> T + Sync) {
    chunks(col, CHUNK, 4, |c, v| {
        let Some(p) = parts.get(c) else { return };
        p.rows.iter().zip(&p.set[k]).for_each(|(r, b)| v[*r as usize - c * CHUNK] = f(*b));
    });
}

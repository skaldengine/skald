//! Was zusammen über die Leitung geht: ein paar Spalten einer Tabelle, ein Stück einer Schicht oder die Zahlen der
//! Straßen. Jeder Teil weiß, wie genau und wie dringend er ist.
use crate::{
    Sim,
    factory::col as part,
    table::{AGE, Data, HEADING, OWN, Type, X, Z},
    town::col::*,
};
use glam::Vec2;

/// Kante eines Stücks einer Schicht in Zellen
const PATCH: usize = 8;

/// Wie eine Zahl zu 32 Bit wird
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum As {
    Same,
    /// In Schritten
    Step(f32),
    /// Auf etwa ein halbes Prozent
    Rough,
}
impl As {
    pub fn pack(self, v: f32) -> u32 {
        match self {
            As::Same => v.to_bits(),
            As::Step(s) => {
                let n = (v / s).round() as i32;
                (n << 1 ^ n >> 31) as u32
            }
            As::Rough if v.abs() < 1e-3 || !v.is_finite() => 0,
            As::Rough => (v.to_bits() + (1 << 14)) & !0x7FFF,
        }
    }
    pub fn unpack(self, v: u32) -> f32 {
        let x = match self {
            As::Step(s) => ((v >> 1) as i32 ^ -((v & 1) as i32)) as f32 * s,
            _ => f32::from_bits(v),
        };
        if x.is_finite() { x } else { 0.0 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Of {
    /// Zeilen einer Tabelle. `first`: samt der Auskunft, ob es sie gibt
    Rows { table: usize, first: bool },
    /// Stücke dieser Spalte der Zellen
    Patch(usize),
    /// Kanten der Straßen: Verkehr und Stau
    Edges,
}
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub of: Of,
    cols: Vec<(usize, As)>,
    /// Menschen und Karren: Ohne Kante sagt der Rest des Weges nichts, und niemand soll sich dafür melden
    pub way: bool,
    pub weight: f32,
    /// Jedes wievielte Mal der Server nachsieht
    pub every: u32,
    /// So viele Spalten am Ende gehen nur mit, wenn sich davor etwas ändert
    quiet: usize,
}
/// Stellen in den Spalten eines Weges
pub(super) const W_EDGE: usize = 1;
pub(super) const W_SINCE: usize = 4;
const WAY: [usize; 8] = [PLACE, EDGE, FROM, TO, SINCE, PREV, NEXT, OUT];

/// Alle Teile. Häuser stehen vorn: Auf sie zeigen die anderen
pub(super) fn parts(s: &Sim) -> Vec<Part> {
    let mut all = vec![];
    let rows = |table: usize, first: bool, cols: Vec<(usize, As)>, weight: f32, every: u32, quiet: usize| Part {
        of: Of::Rows { table, first },
        cols,
        way: false,
        weight,
        every,
        quiet,
    };
    let same = |all: &[usize]| all.iter().map(|c| (*c, As::Same)).collect::<Vec<_>>();
    // Was noch in keinem Teil steht, und am Ende das Alter
    let rest = |table: usize, from: usize, have: &[usize]| {
        let n = s.stage.tables[table].cols.len();
        let left = (from..n).filter(|c| !have.contains(c)).map(|c| (c, As::Rough));
        left.chain([(AGE, As::Step(0.1))]).collect::<Vec<_>>()
    };
    if s.town.is_some() {
        let first = [KIND, X, Z, HEADING, LOOK, SEG, AT, GROWN, RECIPE];
        let hot = [BURNING, DAMAGE, PRESENT, VISITORS];
        all.push(rows(HOUSES, true, same(&first), 60.0, 1, 0));
        let fine = |c: &usize| (*c, As::Step(1.0 / 64.0));
        all.push(rows(HOUSES, false, hot.iter().map(fine).collect(), 4.0, 1, 0));
        all.push(rows(HOUSES, false, rest(HOUSES, OWN, &[&first[..], &hot].concat()), 0.3, 4, 1));
        let mut way = same(&WAY);
        (way[2].1, way[3].1) = (As::Step(1.0 / 16.0), As::Step(1.0 / 16.0));
        let person = [HOME, JOB, WHY, SICK, LUCK];
        let mut walk = way.clone();
        walk.extend(same(&[DOING, UNTIL]));
        all.push(Part { way: true, ..rows(PEOPLE, true, walk, 3.0, 1, 1) });
        let mut cols = same(&person);
        cols.push((AGE, As::Step(0.1)));
        all.push(rows(PEOPLE, false, cols, 1.0, 2, 0));
        let have = [&WAY[..], &person, &[DOING, UNTIL]].concat();
        let mut slow = rest(PEOPLE, OWN, &have);
        slow.pop();
        all.push(rows(PEOPLE, false, slow, 0.15, 4, 0));
        way.extend(same(&[OWNER, TASK, SELLER, BUYER, GOOD]));
        way.extend([(AMOUNT, As::Rough), (UNTIL, As::Same)]);
        all.push(Part { way: true, ..rows(CARTS, true, way, 3.0, 1, 1) });
    }
    if s.factory.is_some() {
        for t in part::BELTS..=part::WAGONS {
            let first = [part::KIND, X, Z, HEADING, part::CELL, part::TURN, part::ONLY];
            // Was sich bewegt, muss zusammen ankommen
            let hot = part::seen(t);
            all.push(rows(t, true, same(&[&first[..], hot].concat()), 6.0, 1, 0));
            all.push(rows(t, false, rest(t, OWN, &[&first[..], hot].concat()), 0.3, 4, 1));
        }
    }
    for k in &s.kinds {
        let (place, own) = match k.mover {
            Some(_) => (As::Step(1.0 / 32.0), OWN + crate::flow::columns().len()),
            None => (As::Same, OWN),
        };
        let turn = if k.mover.is_some() { As::Step(2.0) } else { As::Same };
        all.push(rows(k.table, true, vec![(X, place), (Z, place), (HEADING, turn)], 3.0, 1, 0));
        all.push(rows(k.table, false, rest(k.table, own, &[]), 0.3, 2, 1));
    }
    for l in &s.layers {
        let wide = l.desc.max - l.desc.min;
        let how = if wide > 0.0 && wide < 1e6 { As::Step(wide / 255.0) } else { As::Rough };
        let cols = (0..PATCH * PATCH).map(|k| (k, how)).collect();
        all.push(Part { of: Of::Patch(l.col), cols, way: false, weight: 0.3, every: 8, quiet: 0 });
    }
    if s.town.is_some() {
        let cols = vec![(0, As::Rough), (1, As::Rough)];
        all.push(Part { of: Of::Edges, cols, way: false, weight: 0.2, every: 8, quiet: 0 });
    }
    all
}
impl Part {
    pub fn len(&self) -> usize {
        self.cols.len()
    }
    pub fn table(&self) -> Option<usize> {
        if let Of::Rows { table, .. } = self.of { Some(table) } else { None }
    }
    pub fn is_first(&self) -> bool {
        matches!(self.of, Of::Rows { first: true, .. })
    }
    /// Steht danach jemand woanders in den Listen der Stadt?
    pub fn lists(&self) -> bool {
        self.way || self.table() == Some(PEOPLE) && self.cols.first().is_some_and(|c| c.0 == HOME)
    }
    /// Ort und Richtung einer Zeile, die gleich geschrieben würde
    pub fn place(&self, vals: &[u32]) -> (Vec2, f32) {
        let at = |k: usize| self.cols[k].1.unpack(vals[k]);
        (Vec2::new(at(0), at(1)), at(2))
    }
    pub fn rows(&self, s: &Sim) -> usize {
        let g = &s.stage.ground;
        match self.of {
            Of::Rows { table, .. } => s.stage.tables[table].rows(),
            Of::Patch(_) => g.w.div_ceil(PATCH) * g.h.div_ceil(PATCH),
            Of::Edges => s.town.as_ref().map_or(0, |t| t.traffic.jam.len()),
        }
    }
    /// Bytes einer Zeile, ehe man es besser weiß
    pub fn cost(&self) -> f32 {
        let each = if self.table().is_some() { 1.5 } else { 0.7 };
        2.0 + self.cols.len() as f32 * each
    }
    pub fn is_live(&self, s: &Sim, row: usize) -> bool {
        self.table().is_none_or(|t| s.stage.tables[t].is_live(row))
    }
    /// Zelle Nummer `k` in Stück `row`, `None` = liegt schon außerhalb
    fn cell(&self, s: &Sim, k: usize, row: usize) -> Option<usize> {
        let g = &s.stage.ground;
        let wide = g.w.div_ceil(PATCH);
        let (i, j) = (row % wide * PATCH + k % PATCH, row / wide * PATCH + k / PATCH);
        (i < g.w && j < g.h).then_some(j * g.w + i)
    }
    /// Wo es liegt, für die Reihenfolge
    pub fn at(&self, s: &Sim, row: usize) -> Vec2 {
        let g = &s.stage.ground;
        match self.of {
            Of::Rows { table, .. } => Vec2::new(s.stage.tables[table].f(X)[row], s.stage.tables[table].f(Z)[row]),
            Of::Patch(_) => {
                let wide = g.w.div_ceil(PATCH);
                let p = Vec2::new((row % wide) as f32, (row / wide) as f32) + 0.5;
                g.from + p * PATCH as f32 * g.cell
            }
            Of::Edges => {
                let c = s.town.as_ref().map(|t| &t.roads.segs[row / 2].curve.pts);
                c.and_then(|p| p.get(p.len() / 2)).map_or(g.from, |p| Vec2::from(*p))
            }
        }
    }
    /// Ob es sie gibt und die wievielte Belegung sie ist
    pub fn own(&self, s: &Sim, row: usize) -> u32 {
        self.table().map_or(1, |t| {
            let t = &s.stage.tables[t];
            (t.id(row).turn() as u32) << 1 | t.is_live(row) as u32
        })
    }
    pub fn read(&self, s: &Sim, k: usize, row: usize) -> u32 {
        let (c, how) = self.cols[k];
        match self.of {
            Of::Rows { table, .. } => {
                let t = &s.stage.tables[table];
                if !t.is_live(row) || self.way && (UNTIL..=OUT).contains(&c) && t.u(EDGE)[row] == 0 {
                    return 0;
                }
                match &t.cols[c].data {
                    Data::F(v) => how.pack(v[row]),
                    Data::U(v) => v[row],
                }
            }
            Of::Patch(col) => self.cell(s, k, row).map_or(0, |i| how.pack(s.stage.tables[0].f(col)[i])),
            Of::Edges => s.town.as_ref().map_or(0, |t| {
                let v = if k == 0 { &t.traffic.passed } else { &t.traffic.jam };
                how.pack(v[row])
            }),
        }
    }
    /// Woran man merkt, dass sich etwas geändert hat
    pub fn hash(&self, s: &Sim, row: usize) -> u32 {
        let mut h = if self.is_first() { self.own(s, row) as u64 } else { 1 };
        for k in 0..self.cols.len() - self.quiet {
            h = (h ^ self.read(s, k, row) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
        }
        (h ^ h >> 32) as u32
    }
    pub fn write(&self, s: &mut Sim, k: usize, row: usize, v: u32) {
        let (c, how) = self.cols[k];
        match self.of {
            Of::Rows { table, .. } => {
                let v = if s.stage.tables[table].cols[c].kind == Type::Number { v } else { fits(s, table, c, v) };
                match &mut s.stage.tables[table].cols[c].data {
                    Data::F(x) => x[row] = how.unpack(v),
                    Data::U(x) => x[row] = v,
                }
            }
            Of::Patch(col) => {
                if let Some(i) = self.cell(s, k, row) {
                    s.stage.tables[0].f_mut(col)[i] = how.unpack(v);
                }
            }
            Of::Edges => {
                if let Some(t) = &mut s.town {
                    let to = if k == 0 { &mut t.traffic.passed } else { &mut t.traffic.jam };
                    to.iter_mut().skip(row).take(1).for_each(|x| *x = how.unpack(v));
                }
            }
        }
    }
}
/// Was von draußen kommt, darf auf nichts zeigen, das es nicht gibt: Damit wird später gerechnet
pub(super) fn fits(s: &Sim, table: usize, c: usize, v: u32) -> u32 {
    if let Some(f) = s.factory.as_ref().filter(|_| table <= part::WAGONS) {
        return f.sound(&s.stage, table, c, v);
    }
    let most = match (&s.stage.tables[table].cols[c].kind, &s.town) {
        (Type::Choice(w), _) => w.len().saturating_sub(1),
        (_, Some(t)) => {
            let segs = t.roads.segs.len();
            match (table, c) {
                (PEOPLE | CARTS, EDGE) if v == DIRECT => return v,
                (PEOPLE | CARTS, EDGE | PREV | NEXT) => segs * 2,
                (HOUSES, SEG) => segs,
                (HOUSES, RECIPE) => s.desc.recipe.len(),
                (PEOPLE, WHY) => t.list.needs.len(),
                (CARTS, GOOD) => t.list.goods.len(),
                _ => return v,
            }
        }
        _ => return v,
    };
    if v as usize <= most { v } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_come_back() {
        for v in [0.0, 1.0, -1.0, 37.4, -812.03, 1e5] {
            assert!((As::Step(0.25).unpack(As::Step(0.25).pack(v)) - v).abs() <= 0.125, "{v}");
            assert!((As::Rough.unpack(As::Rough.pack(v)) - v).abs() <= v.abs() * 0.005, "{v}");
            assert_eq!(As::Same.unpack(As::Same.pack(v)), v);
        }
        assert_eq!(As::Rough.pack(f32::NAN), 0);
        assert_eq!(As::Same.unpack(f32::INFINITY.to_bits()), 0.0);
    }
}

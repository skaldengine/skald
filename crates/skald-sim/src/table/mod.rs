//! Tabellen: eine Zeile je Ding, eine Spalte je Eigenschaft. Spalten liegen am Stück im Speicher, darum rechnen Regeln
//! über Hunderttausende in Bruchteilen einer Millisekunde.
mod id;

pub use id::{Id, MOST};

use id::next_turn;
use std::sync::Arc;

/// Spalten, die jede Tabelle von Dingen hat
pub const X: usize = 0;
pub const Z: usize = 1;
/// Sekunden, bei Menschen Jahre
pub const AGE: usize = 2;
/// Grad, wie überall in Skald
pub const HEADING: usize = 3;
pub const OWN: usize = 4;

/// Was eine Spalte bedeutet. Alle sind 32 Bit breit
#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Number,
    /// Ganze Zahl: Zähler, Zeitpunkte, Kanten
    Whole,
    Flag,
    /// Zeigt auf ein Ding dieser Tabelle
    Ref(usize),
    Choice(Arc<[String]>),
}
#[derive(Clone, Debug)]
pub enum Data {
    F(Vec<f32>),
    U(Vec<u32>),
}
#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub kind: Type,
    pub data: Data,
    /// Erster Wert
    pub first: f32,
    /// Nur für die Systeme: Skripte und Regeln dürfen sie lesen, nicht setzen
    pub fixed: bool,
}
impl Column {
    pub fn new(name: &str, kind: Type) -> Self {
        let data = if kind == Type::Number { Data::F(vec![]) } else { Data::U(vec![]) };
        Self { name: name.into(), kind, data, first: 0.0, fixed: false }
    }
    pub fn starts(mut self, v: f32) -> Self {
        self.first = v;
        self
    }
    pub fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }
    fn grow(&mut self) {
        match &mut self.data {
            Data::F(v) => v.push(self.first),
            Data::U(v) => v.push(self.first as u32),
        }
    }
    fn reset(&mut self, row: usize) {
        match &mut self.data {
            Data::F(v) => v[row] = self.first,
            Data::U(v) => v[row] = self.first as u32,
        }
    }
    /// Als Zahl, wie Formeln sie sehen
    #[inline]
    pub fn get(&self, row: usize) -> f32 {
        match &self.data {
            Data::F(v) => v[row],
            Data::U(v) => v[row] as f32,
        }
    }
    #[inline]
    pub fn set(&mut self, row: usize, x: f32) {
        match &mut self.data {
            Data::F(v) => v[row] = x,
            Data::U(v) => v[row] = x.max(0.0) as u32,
        }
    }
    pub fn len(&self) -> usize {
        match &self.data {
            Data::F(v) => v.len(),
            Data::U(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Clone, Debug)]
pub struct Table {
    pub name: String,
    pub cols: Vec<Column>,
    /// Wievielte Belegung jeder Zeile
    turn: Vec<u16>,
    /// 1 = belegt. Als Zahl statt als Bit: Regeln maskieren damit
    live: Vec<u32>,
    free: Vec<u32>,
    count: usize,
    pub most: usize,
}
impl Table {
    pub fn new(name: &str) -> Self {
        let n = |n| Column::new(n, Type::Number);
        let cols = vec![n("x").fixed(), n("z").fixed(), n("age"), n("heading")];
        Self { cols, ..Self::bare(name) }
    }
    /// Ohne die gemeinsamen Spalten: für Zellen
    pub fn bare(name: &str) -> Self {
        Self { name: name.into(), cols: vec![], turn: vec![], live: vec![], free: vec![], count: 0, most: MOST }
    }
    pub fn at_most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }
    pub fn add(&mut self, c: Column) -> usize {
        self.cols.push(c);
        self.cols.len() - 1
    }
    /// So viele Zeilen auf einmal, alle belegt
    pub fn fill(&mut self, n: usize) {
        for c in &mut self.cols {
            match &mut c.data {
                Data::F(v) => v.resize(n, c.first),
                Data::U(v) => v.resize(n, c.first as u32),
            }
        }
        self.turn = vec![1; n];
        self.live = vec![1; n];
        self.count = n;
    }
    pub fn col(&self, name: &str) -> Option<usize> {
        self.cols.iter().position(|c| c.name == name)
    }
    /// Zeilen samt den leeren
    #[inline]
    pub fn rows(&self) -> usize {
        self.turn.len()
    }
    #[inline]
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn live(&self) -> &[u32] {
        &self.live
    }
    #[inline]
    pub fn is_live(&self, row: usize) -> bool {
        self.live.get(row).is_some_and(|l| *l != 0)
    }
    /// Neue Zeile mit den ersten Werten, `None`, wenn die Tabelle voll ist
    pub fn spawn(&mut self) -> Option<Id> {
        if self.count >= self.most.min(MOST) {
            return None;
        }
        self.count += 1;
        if let Some(r) = self.free.pop() {
            let r = r as usize;
            self.live[r] = 1;
            self.cols.iter_mut().for_each(|c| c.reset(r));
            return Some(Id::new(r, self.turn[r]));
        }
        self.cols.iter_mut().for_each(Column::grow);
        self.turn.push(1);
        self.live.push(1);
        Some(Id::new(self.turn.len() - 1, 1))
    }
    /// An eine Stelle setzen, auch für das Bild davor
    pub fn put(&mut self, row: usize, at: glam::Vec2, heading: f32) {
        self.f_mut(X)[row] = at.x;
        self.f_mut(Z)[row] = at.y;
        self.f_mut(HEADING)[row] = heading;
        if self.cols.get(crate::flow::WAS_X).is_some_and(|c| c.name == "was_x") {
            self.f_mut(crate::flow::WAS_X)[row] = at.x;
            self.f_mut(crate::flow::WAS_Z)[row] = at.y;
        }
    }
    pub fn remove(&mut self, row: usize) {
        if !self.is_live(row) {
            return;
        }
        self.live[row] = 0;
        self.turn[row] = next_turn(self.turn[row]);
        self.free.push(row as u32);
        self.count -= 1;
    }
    /// Eine Zeile so belegen wie dort, wo gerechnet wird. `true`: Hier ist jetzt etwas anderes als vorher
    pub(crate) fn claim(&mut self, row: usize, turn: u16, live: bool) -> bool {
        while self.rows() <= row {
            self.cols.iter_mut().for_each(Column::grow);
            self.turn.push(1);
            self.live.push(0);
        }
        let was = self.is_live(row);
        let new = was != live || self.turn[row] != turn;
        if new && live {
            self.cols.iter_mut().for_each(|c| c.reset(row));
        }
        (self.turn[row], self.live[row]) = (turn, live as u32);
        self.count = self.count + live as usize - was as usize;
        new
    }
    /// Danach wieder selbst Zeilen vergeben
    pub(crate) fn refree(&mut self) {
        self.free = (0..self.rows()).rev().filter(|r| self.live[*r] == 0).map(|r| r as u32).collect();
    }
    #[inline]
    pub fn id(&self, row: usize) -> Id {
        Id::new(row, self.turn[row])
    }
    /// Zeile, wenn es das Ding noch gibt
    #[inline]
    pub fn at(&self, id: Id) -> Option<usize> {
        let r = id.row();
        (id.some() && self.is_live(r) && self.turn[r] == id.turn()).then_some(r)
    }
    #[inline]
    pub fn f(&self, col: usize) -> &[f32] {
        match &self.cols[col].data {
            Data::F(v) => v,
            Data::U(_) => panic!("{}.{} is not a number", self.name, self.cols[col].name),
        }
    }
    #[inline]
    pub fn f_mut(&mut self, col: usize) -> &mut [f32] {
        match &mut self.cols[col].data {
            Data::F(v) => v,
            Data::U(_) => panic!("a column of numbers"),
        }
    }
    /// Die Spalte selbst, um sie im Ganzen zu tauschen
    pub(crate) fn f_vec(&mut self, col: usize) -> &mut Vec<f32> {
        match &mut self.cols[col].data {
            Data::F(v) => v,
            Data::U(_) => panic!("a column of numbers"),
        }
    }
    #[inline]
    pub fn u(&self, col: usize) -> &[u32] {
        match &self.cols[col].data {
            Data::U(v) => v,
            Data::F(_) => panic!("{}.{} is a number", self.name, self.cols[col].name),
        }
    }
    #[inline]
    pub fn u_mut(&mut self, col: usize) -> &mut [u32] {
        match &mut self.cols[col].data {
            Data::U(v) => v,
            Data::F(_) => panic!("a column of whole numbers"),
        }
    }
    /// Alle belegten Zeilen der Reihe nach
    pub fn each(&self) -> impl Iterator<Item = usize> + '_ {
        self.live.iter().enumerate().filter(|l| *l.1 != 0).map(|l| l.0)
    }
    pub(crate) fn turns(&self) -> &[u16] {
        &self.turn
    }
    pub(crate) fn frees(&self) -> &[u32] {
        &self.free
    }
    /// Belegung aus einem Spielstand. Die Spalten haben danach alle dieselbe Länge
    pub(crate) fn restore(&mut self, turn: Vec<u16>, live: Vec<u32>, free: Vec<u32>) {
        let n = turn.len();
        self.count = live.iter().filter(|l| **l != 0).count();
        (self.turn, self.live, self.free) = (turn, live, free);
        for c in &mut self.cols {
            match &mut c.data {
                Data::F(v) => v.resize(n, c.first),
                Data::U(v) => v.resize(n, c.first as u32),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_reference_notices_that_its_thing_is_gone() {
        let mut t = Table::new("fox");
        let e = t.add(Column::new("energy", Type::Number).starts(3.0));
        let (a, b) = (t.spawn().unwrap(), t.spawn().unwrap());
        t.f_mut(e)[a.row()] = 9.0;
        t.remove(a.row());
        assert_eq!((t.at(a), t.at(b), t.count()), (None, Some(1), 1));
        let c = t.spawn().unwrap();
        assert_eq!((c.row(), t.f(e)[c.row()]), (a.row(), 3.0));
        assert_eq!((t.at(a), t.at(c)), (None, Some(0)));
        assert_eq!(t.at(Id::NONE), None);
    }
}

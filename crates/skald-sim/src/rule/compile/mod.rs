//! Übersetzen: Namen auflösen, Arten prüfen, gleiche Teile nur einmal rechnen, Festes gleich ausrechnen.
use super::{
    math::{One, Two},
    parse::{Bin, Ex, Node, parse},
    program::{Clock, Op, Program, Reg, Val},
};
use crate::table::{Table, Type};
use anyhow::{Context, Result, bail};
use std::sync::Arc;

mod call;

/// Tabelle der Zellen
pub const CELLS: usize = 0;

/// Was Formeln kennen
pub struct Scope<'a> {
    pub tables: &'a [Table],
    /// Tabelle, deren Zeilen gerechnet werden
    pub own: usize,
    pub params: &'a [(String, f32)],
    pub goals: &'a [String],
}
pub struct Compiler<'a> {
    s: &'a Scope<'a>,
    p: Program,
    luck: u32,
}
impl<'a> Compiler<'a> {
    pub fn new(s: &'a Scope<'a>, salt: u32) -> Self {
        Self { s, p: Program::default(), luck: salt }
    }
    pub fn done(self) -> Program {
        self.p
    }
    /// Eine Zahl oder Bedingung
    pub fn number(&mut self, text: &str) -> Result<Reg> {
        self.with(text, |c, n| c.num(n))
    }
    pub fn dir(&mut self, text: &str) -> Result<(Reg, Reg)> {
        self.with(text, |c, n| match c.value(n)? {
            Val::Dir(x, z) => Ok((x, z)),
            _ => bail!("a direction belongs here, such as toward(…), way(…) or vec(x, z)"),
        })
    }
    /// Ein Bezug auf irgendein Ding, dazu seine Tabelle
    pub fn target(&mut self, text: &str) -> Result<(Reg, usize)> {
        self.with(text, |c, n| c.who(n))
    }
    /// Passend für eine Spalte dieser Art
    pub fn fitting(&mut self, text: &str, kind: &Type) -> Result<Val> {
        self.with(text, |c, n| match kind {
            Type::Ref(t) => match c.value(n)? {
                Val::Ref(r, k) if k.is_none_or(|k| k == *t) => Ok(Val::Ref(r, Some(*t))),
                _ => bail!("a reference to '{}' belongs here, or none", c.s.tables[*t].name),
            },
            Type::Choice(list) => Ok(Val::Num(c.word(n, list)?)),
            _ => Ok(Val::Num(c.num(n)?)),
        })
    }
    /// Für eine Auswahl: eines ihrer Wörter, auch hinter `if … then … else`, oder dessen Nummer
    fn word(&mut self, n: &Node, list: &[String]) -> Result<Reg> {
        match &n.ex {
            Ex::Name(w) if list.contains(w) => {
                Ok(self.push(Op::Num(list.iter().position(|l| l == w).unwrap_or(0) as f32)))
            }
            Ex::If(c, a, b) => {
                let (c, a, b) = (self.num(c)?, self.word(a, list)?, self.word(b, list)?);
                Ok(self.push(Op::Select(c, a, b)))
            }
            _ => self.num(n).with_context(|| format!("one of {} belongs here", list.join(", "))),
        }
    }
    /// Die Wörter der Auswahl, die hier gelesen wird: `state` oder `prey.state`
    fn words(&mut self, n: &Node) -> Option<Arc<[String]>> {
        let (t, f) = match &n.ex {
            Ex::Name(f) => (self.s.own, f),
            Ex::Field(a, f) => (self.who(a).ok()?.1, f),
            _ => return None,
        };
        let t = &self.s.tables[t];
        if let Type::Choice(list) = &t.cols[t.col(f)?].kind { Some(list.clone()) } else { None }
    }
    fn with<T>(&mut self, text: &str, f: impl FnOnce(&mut Self, &Node) -> Result<T>) -> Result<T> {
        let n = parse(text)?;
        f(self, &n).with_context(|| format!("in the formula '{text}'"))
    }
    fn push(&mut self, op: Op) -> Reg {
        if let Some((_, r)) = self.p.steps.iter().find(|s| s.0 == op) {
            return *r;
        }
        let r = self.p.regs;
        self.p.regs += op.width();
        self.p.steps.push((op, r));
        r
    }
    fn fixed(&self, r: Reg) -> Option<f32> {
        self.p.steps.iter().find_map(|s| if let (Op::Num(v), true) = (&s.0, s.1 == r) { Some(*v) } else { None })
    }
    fn one(&mut self, f: One, a: Reg) -> Reg {
        let op = self.fixed(a).map_or(Op::One(f, a), |a| Op::Num(f.one(a)));
        self.push(op)
    }
    fn two(&mut self, f: Two, a: Reg, b: Reg) -> Reg {
        let op = match (self.fixed(a), self.fixed(b)) {
            (Some(a), Some(b)) => Op::Num(f.one(a, b)),
            _ => Op::Two(f, a, b),
        };
        self.push(op)
    }
    fn bin(&mut self, f: Bin, a: Reg, b: Reg) -> Reg {
        self.two(Two::Bin(f), a, b)
    }
    /// Zelle unter der Zeile
    pub fn place(&mut self) -> Reg {
        self.cell()
    }
    fn cell(&mut self) -> Reg {
        self.push(Op::Cell)
    }
    fn num(&mut self, n: &Node) -> Result<Reg> {
        match self.value(n)? {
            Val::Num(r) => Ok(r),
            Val::Ref(..) => {
                bail!("column {}: this is a thing, not a number. exists(…) asks whether it is there", n.at + 1)
            }
            Val::Dir(..) => bail!("column {}: this is a direction, not a number. length(…) is its length", n.at + 1),
        }
    }
    fn who(&mut self, n: &Node) -> Result<(Reg, usize)> {
        match self.value(n)? {
            Val::Ref(r, Some(t)) => Ok((r, t)),
            _ => bail!("column {}: a reference to a thing belongs here, such as nearest(kind, radius)", n.at + 1),
        }
    }
    fn table(&self, n: &Node) -> Result<usize> {
        let list = || self.s.tables.iter().map(|t| &t.name[..]).collect::<Vec<_>>().join(", ");
        let Ex::Name(w) = &n.ex else { bail!("column {}: the name of a kind belongs here: {}", n.at + 1, list()) };
        let t = self.s.tables.iter().position(|t| t.name == *w);
        t.with_context(|| format!("column {}: there is no kind '{w}'. Known: {}", n.at + 1, list()))
    }
    fn layer(&self, n: &Node) -> Result<usize> {
        let Ex::Name(w) = &n.ex else { bail!("column {}: the name of a layer belongs here", n.at + 1) };
        let have = || self.s.tables[CELLS].cols.iter().map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
        let c = self.s.tables[CELLS].col(w);
        c.with_context(|| format!("column {}: there is no layer '{w}'. Known: {}", n.at + 1, have()))
    }
    fn number_column(&self, t: usize, n: &Node) -> Result<usize> {
        let Ex::Name(w) = &n.ex else { bail!("column {}: the name of a field belongs here", n.at + 1) };
        let c = self.s.tables[t].col(w).filter(|c| !matches!(self.s.tables[t].cols[*c].kind, Type::Ref(_)));
        c.with_context(|| format!("column {}: '{}' has no number '{w}'", n.at + 1, self.s.tables[t].name))
    }
    fn name(&mut self, w: &str, at: usize) -> Result<Val> {
        let own = &self.s.tables[self.s.own];
        if let Some(c) = own.col(w) {
            return Ok(match own.cols[c].kind {
                Type::Ref(t) => Val::Ref(self.push(Op::OwnBits(c)), Some(t)),
                _ => Val::Num(self.push(Op::Own(c))),
            });
        }
        let clock = match w {
            "dt" => Some(Clock::Dt),
            "time" => Some(Clock::Time),
            "day" => Some(Clock::Day),
            "hour" => Some(Clock::Hour),
            "year" => Some(Clock::Year),
            _ => None,
        };
        if let Some(c) = clock {
            return Ok(Val::Num(self.push(Op::Clock(c))));
        }
        match w {
            "x" if self.s.own == CELLS => return Ok(Val::Num(self.push(Op::CellX))),
            "z" if self.s.own == CELLS => return Ok(Val::Num(self.push(Op::CellZ))),
            "none" => return Ok(Val::Ref(self.push(Op::Num(0.0)), None)),
            "me" if self.s.own != CELLS => return Ok(Val::Ref(self.push(Op::Me), Some(self.s.own))),
            _ => {}
        }
        if let Some(col) = self.s.tables[CELLS].col(w) {
            let at = self.cell();
            return Ok(Val::Num(self.push(Op::Layer { at, col })));
        }
        if let Some(i) = self.s.params.iter().position(|p| p.0 == w) {
            return Ok(Val::Num(self.push(Op::Param(i))));
        }
        let fields = own.cols.iter().map(|c| &c.name[..]).collect::<Vec<_>>().join(", ");
        bail!("column {}: '{w}' is neither a field of '{}' ({fields}) nor a layer or [param]", at + 1, own.name)
    }
    pub(super) fn value(&mut self, n: &Node) -> Result<Val> {
        Ok(match &n.ex {
            Ex::Num(v) => Val::Num(self.push(Op::Num(*v))),
            Ex::Name(w) => self.name(w, n.at)?,
            Ex::Field(a, f) => {
                let (who, table) = self.who(a)?;
                let t = &self.s.tables[table];
                let Some(col) = t.col(f) else { bail!("column {}: '{}' has no field '{f}'", n.at + 1, t.name) };
                match t.cols[col].kind {
                    Type::Ref(k) => Val::Ref(self.push(Op::OfBits { who, table, col }), Some(k)),
                    _ => Val::Num(self.push(Op::Of { who, table, col })),
                }
            }
            Ex::Not(a) => {
                let a = self.num(a)?;
                Val::Num(self.one(One::Not, a))
            }
            Ex::Minus(a) => match self.value(a)? {
                Val::Dir(x, z) => Val::Dir(self.one(One::Minus, x), self.one(One::Minus, z)),
                _ => {
                    let a = self.num(a)?;
                    Val::Num(self.one(One::Minus, a))
                }
            },
            Ex::If(c, a, b) => {
                let c = self.num(c)?;
                match (self.value(a)?, self.value(b)?) {
                    (Val::Num(a), Val::Num(b)) => Val::Num(self.push(Op::Select(c, a, b))),
                    (Val::Dir(a, d), Val::Dir(b, e)) => {
                        Val::Dir(self.push(Op::Select(c, a, b)), self.push(Op::Select(c, d, e)))
                    }
                    (Val::Ref(a, t), Val::Ref(b, u)) if t.is_none() || u.is_none() || t == u => {
                        Val::Ref(self.push(Op::SelectBits(c, a, b)), t.or(u))
                    }
                    _ => bail!("column {}: both sides of 'if' have to be of the same sort", n.at + 1),
                }
            }
            Ex::Bin(o, a, b) => self.binary(*o, a, b, n.at)?,
            Ex::Call(f, args) => self.call(f, args, n.at)?,
        })
    }
    fn binary(&mut self, o: Bin, a: &Node, b: &Node, at: usize) -> Result<Val> {
        // `state == asleep`: Namen einer Auswahl gelten nur neben ihrer Spalte
        for (col, word) in [(a, b), (b, a)] {
            let Ex::Name(w) = &word.ex else { continue };
            let Some(list) = self.words(col) else { continue };
            if let Some(i) = list.iter().position(|l| l == w) {
                let (c, v) = (self.num(col)?, self.push(Op::Num(i as f32)));
                return Ok(Val::Num(self.bin(o, c, v)));
            }
        }
        Ok(match (self.value(a)?, self.value(b)?, o) {
            (Val::Num(a), Val::Num(b), _) => Val::Num(self.bin(o, a, b)),
            (Val::Dir(x, z), Val::Dir(u, w), Bin::Add | Bin::Sub) => Val::Dir(self.bin(o, x, u), self.bin(o, z, w)),
            (Val::Dir(x, z), Val::Num(k), Bin::Mul | Bin::Div) => Val::Dir(self.bin(o, x, k), self.bin(o, z, k)),
            (Val::Num(k), Val::Dir(x, z), Bin::Mul) => Val::Dir(self.bin(o, x, k), self.bin(o, z, k)),
            (Val::Ref(a, _), Val::Ref(b, _), Bin::Eq) => Val::Num(self.push(Op::Same(a, b))),
            (Val::Ref(a, _), Val::Ref(b, _), Bin::Ne) => {
                let same = self.push(Op::Same(a, b));
                Val::Num(self.one(One::Not, same))
            }
            _ => bail!("column {}: these two cannot be combined like this", at + 1),
        })
    }
}

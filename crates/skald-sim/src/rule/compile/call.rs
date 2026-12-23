//! Funktionen in Formeln: Rechnen, Zufall, Nachbarn, Richtungen.
use super::{CELLS, Compiler};
use crate::rule::{
    math::{One, Two},
    parse::{Bin, Ex, Node},
    program::{Op, Reg, Val},
};
use anyhow::{Result, bail};

impl Compiler<'_> {
    pub(super) fn call(&mut self, f: &str, a: &[Node], at: usize) -> Result<Val> {
        let one = match f {
            "abs" => Some(One::Abs),
            "sqrt" => Some(One::Sqrt),
            "floor" => Some(One::Floor),
            "ceil" => Some(One::Ceil),
            "sin" => Some(One::Sin),
            "cos" => Some(One::Cos),
            "exp" => Some(One::Exp),
            "log" => Some(One::Log),
            "sign" => Some(One::Sign),
            _ => None,
        };
        if let (Some(o), [x]) = (one, a) {
            let x = self.num(x)?;
            return Ok(Val::Num(self.one(o, x)));
        }
        Ok(match (f, a) {
            ("min" | "max", [_, _, ..]) => {
                let (o, mut r) = (if f == "min" { Two::Min } else { Two::Max }, self.num(&a[0])?);
                for n in &a[1..] {
                    let b = self.num(n)?;
                    r = self.two(o, r, b);
                }
                Val::Num(r)
            }
            ("clamp", [x, lo, hi]) => {
                let (x, lo, hi) = (self.num(x)?, self.num(lo)?, self.num(hi)?);
                let r = self.two(Two::Max, x, lo);
                Val::Num(self.two(Two::Min, r, hi))
            }
            ("mix", [p, q, t]) => {
                let (p, q, t) = (self.num(p)?, self.num(q)?, self.num(t)?);
                let d = self.bin(Bin::Sub, q, p);
                let d = self.bin(Bin::Mul, d, t);
                Val::Num(self.bin(Bin::Add, p, d))
            }
            ("step", [e, x]) => {
                let (e, x) = (self.num(e)?, self.num(x)?);
                Val::Num(self.bin(Bin::Ge, x, e))
            }
            ("smooth", [p, q, x]) => Val::Num(self.smooth(p, q, x)?),
            ("rand" | "chance", _) => Val::Num(self.rand(f, a, at)?),
            ("noise", [x, z, s]) => {
                let op = Op::Noise(self.num(x)?, self.num(z)?, self.num(s)?);
                Val::Num(self.push(op))
            }
            ("exists", [w]) => {
                let (who, table) = self.who(w)?;
                Val::Num(self.push(Op::Exists { who, table }))
            }
            ("distance", [w]) => {
                let (who, table) = self.who(w)?;
                Val::Num(self.push(Op::Distance { who, table }))
            }
            ("near" | "nearest", [k, r]) => self.near(f, k, r, None)?,
            ("near" | "nearest", [k, r, w]) => self.near(f, k, r, Some(w))?,
            ("total", [k]) => {
                let t = self.table(k)?;
                Val::Num(self.push(Op::Total(t)))
            }
            ("at" | "around" | "highest" | "slope", [l]) => {
                let (col, at) = (self.layer(l)?, self.cell());
                match f {
                    "at" => Val::Num(self.push(Op::Layer { at, col })),
                    "around" => Val::Num(self.push(Op::Around { at, col })),
                    "highest" => Val::Num(self.push(Op::Highest { at, col })),
                    _ => self.pair(Op::Slope { at, col }),
                }
            }
            _ => return self.steer(f, a, at),
        })
    }
    fn pair(&mut self, op: Op) -> Val {
        let r = self.push(op);
        Val::Dir(r, r + 1)
    }
    fn near(&mut self, f: &str, k: &Node, r: &Node, field: Option<&Node>) -> Result<Val> {
        let (table, r) = (self.table(k)?, self.num(r)?);
        if table == CELLS {
            bail!("column {}: near and nearest look for things. For cells there are around and highest", k.at + 1);
        }
        let col = field.map(|n| self.number_column(table, n)).transpose()?;
        self.p.near.push((table, self.fixed(r).unwrap_or(16.0)));
        Ok(if f == "near" {
            Val::Num(self.push(Op::Near { table, r, col }))
        } else {
            Val::Ref(self.push(Op::Nearest { table, r, col }), Some(table))
        })
    }
    fn smooth(&mut self, p: &Node, q: &Node, x: &Node) -> Result<Reg> {
        let (p, q, x) = (self.num(p)?, self.num(q)?, self.num(x)?);
        let (up, wide) = (self.bin(Bin::Sub, x, p), self.bin(Bin::Sub, q, p));
        let t = self.bin(Bin::Div, up, wide);
        let (zero, one, two, three) =
            (self.push(Op::Num(0.0)), self.push(Op::Num(1.0)), self.push(Op::Num(2.0)), self.push(Op::Num(3.0)));
        let t = self.two(Two::Max, t, zero);
        let t = self.two(Two::Min, t, one);
        let (sq, twice) = (self.bin(Bin::Mul, t, t), self.bin(Bin::Mul, t, two));
        let rest = self.bin(Bin::Sub, three, twice);
        Ok(self.bin(Bin::Mul, sq, rest))
    }
    fn rand(&mut self, f: &str, a: &[Node], at: usize) -> Result<Reg> {
        self.luck += 1;
        let r = self.push(Op::Rand(self.luck));
        Ok(match (f, a) {
            ("rand", []) => r,
            ("rand", [lo, hi]) => {
                let (lo, hi) = (self.num(lo)?, self.num(hi)?);
                let d = self.bin(Bin::Sub, hi, lo);
                let d = self.bin(Bin::Mul, d, r);
                self.bin(Bin::Add, lo, d)
            }
            ("chance", [p]) => {
                let p = self.num(p)?;
                self.bin(Bin::Lt, r, p)
            }
            _ => bail!("column {}: write rand(), rand(from, to) or chance(p)", at + 1),
        })
    }
    /// Richtungen
    fn steer(&mut self, f: &str, a: &[Node], at: usize) -> Result<Val> {
        Ok(match (f, a) {
            ("vec", [x, z]) => Val::Dir(self.num(x)?, self.num(z)?),
            ("length", [d]) => {
                let Val::Dir(x, z) = self.value(d)? else {
                    bail!("column {}: length needs a direction", at + 1);
                };
                Val::Num(self.two(Two::Length, x, z))
            }
            ("toward" | "away", [w]) => {
                let (who, table) = self.who(w)?;
                let v = self.pair(Op::Toward { who, table });
                match v {
                    Val::Dir(x, z) if f == "away" => Val::Dir(self.one(One::Minus, x), self.one(One::Minus, z)),
                    v => v,
                }
            }
            ("dir", [d]) => {
                let d = self.num(d)?;
                Val::Dir(self.one(One::DirX, d), self.one(One::DirZ, d))
            }
            ("ahead" | "wander", []) => {
                let own = &self.s.tables[self.s.own];
                let Some(c) = own.col("heading") else { bail!("column {}: '{}' has no heading", at + 1, own.name) };
                let mut h = self.push(Op::Own(c));
                if f == "wander" {
                    // Ein wenig neben der eigenen Richtung: ergibt weiche Bögen
                    self.luck += 1;
                    let (r, half, wide) =
                        (self.push(Op::Rand(self.luck)), self.push(Op::Num(0.5)), self.push(Op::Num(150.0)));
                    let r = self.bin(Bin::Sub, r, half);
                    let r = self.bin(Bin::Mul, r, wide);
                    h = self.bin(Bin::Add, h, r);
                }
                Val::Dir(self.one(One::DirX, h), self.one(One::DirZ, h))
            }
            ("way", [g]) => {
                let Ex::Name(w) = &g.ex else { bail!("column {}: way needs the name of a [goal]", g.at + 1) };
                let Some(i) = self.s.goals.iter().position(|n| n == w) else {
                    bail!("column {}: there is no [goal.{w}]. Known: {}", g.at + 1, self.s.goals.join(", "))
                };
                self.pair(Op::Way(i))
            }
            _ => bail!("column {}: there is no function {f} with {} arguments", at + 1, a.len()),
        })
    }
}

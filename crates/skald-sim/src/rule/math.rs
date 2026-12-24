//! Rechnen mit Blöcken von 256 Zeilen. Die Schleifen sind so geschrieben, dass der Compiler die Vektoreinheit nimmt.
use super::parse::Bin;
use crate::exact;
use bytemuck::{Pod, Zeroable};

pub const N: usize = 256;

/// Werte einer Formel für bis zu 256 Zeilen. Bezüge stehen darin mit denselben Bits
#[repr(C, align(64))]
#[derive(Clone, Copy, Zeroable, Pod)]
pub struct Lane(pub [f32; N]);
impl Lane {
    #[inline]
    pub fn bits(&self) -> &[u32; N] {
        bytemuck::cast_ref(&self.0)
    }
    #[inline]
    pub fn bits_mut(&mut self) -> &mut [u32; N] {
        bytemuck::cast_mut(&mut self.0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum One {
    Minus,
    Not,
    Abs,
    Sqrt,
    Floor,
    Ceil,
    Sin,
    Cos,
    Exp,
    Log,
    Sign,
    /// Grad zu den Teilen einer Richtung: x und z
    DirX,
    DirZ,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Two {
    Bin(Bin),
    Min,
    Max,
    Length,
}

#[inline(always)]
fn yes(b: bool) -> f32 {
    b as u32 as f32
}
#[inline(always)]
fn each1(d: &mut Lane, a: &Lane, f: impl Fn(f32) -> f32) {
    for (d, a) in d.0.iter_mut().zip(&a.0) {
        *d = f(*a);
    }
}
#[inline(always)]
fn each2(d: &mut Lane, a: &Lane, b: &Lane, f: impl Fn(f32, f32) -> f32) {
    for ((d, a), b) in d.0.iter_mut().zip(&a.0).zip(&b.0) {
        *d = f(*a, *b);
    }
}
impl One {
    /// Für feste Werte schon beim Übersetzen
    pub fn one(self, a: f32) -> f32 {
        let (mut d, mut l) = (Lane::zeroed(), Lane::zeroed());
        l.0[0] = a;
        self.run(&mut d, &l);
        d.0[0]
    }
    pub fn run(self, d: &mut Lane, a: &Lane) {
        match self {
            One::Minus => each1(d, a, |a| -a),
            One::Not => each1(d, a, |a| yes(a == 0.0)),
            One::Abs => each1(d, a, f32::abs),
            One::Sqrt => each1(d, a, |a| a.max(0.0).sqrt()),
            One::Floor => each1(d, a, f32::floor),
            One::Ceil => each1(d, a, f32::ceil),
            One::Sin => each1(d, a, exact::sin),
            One::Cos => each1(d, a, exact::cos),
            One::Exp => each1(d, a, |a| exact::exp(a.min(80.0))),
            One::Log => each1(d, a, |a| exact::ln(a.max(1e-30))),
            One::Sign => each1(d, a, |a| yes(a > 0.0) - yes(a < 0.0)),
            One::DirX => each1(d, a, |a| -exact::sin(a.to_radians())),
            One::DirZ => each1(d, a, |a| -exact::cos(a.to_radians())),
        }
    }
}
impl Two {
    pub fn one(self, a: f32, b: f32) -> f32 {
        let (mut d, mut l, mut r) = (Lane::zeroed(), Lane::zeroed(), Lane::zeroed());
        (l.0[0], r.0[0]) = (a, b);
        self.run(&mut d, &l, &r);
        d.0[0]
    }
    pub fn run(self, d: &mut Lane, a: &Lane, b: &Lane) {
        match self {
            Two::Min => each2(d, a, b, |a, b| if a < b { a } else { b }),
            Two::Max => each2(d, a, b, |a, b| if a > b { a } else { b }),
            Two::Length => each2(d, a, b, |a, b| (a * a + b * b).sqrt()),
            Two::Bin(o) => match o {
                Bin::Or => each2(d, a, b, |a, b| yes((a != 0.0) | (b != 0.0))),
                Bin::And => each2(d, a, b, |a, b| yes((a != 0.0) & (b != 0.0))),
                Bin::Lt => each2(d, a, b, |a, b| yes(a < b)),
                Bin::Le => each2(d, a, b, |a, b| yes(a <= b)),
                Bin::Gt => each2(d, a, b, |a, b| yes(a > b)),
                Bin::Ge => each2(d, a, b, |a, b| yes(a >= b)),
                Bin::Eq => each2(d, a, b, |a, b| yes(a == b)),
                Bin::Ne => each2(d, a, b, |a, b| yes(a != b)),
                Bin::Add => each2(d, a, b, |a, b| a + b),
                Bin::Sub => each2(d, a, b, |a, b| a - b),
                Bin::Mul => each2(d, a, b, |a, b| a * b),
                // Durch null gibt null: Eine Formel soll keine Welt mit NaN vergiften
                Bin::Div => each2(d, a, b, |a, b| if b == 0.0 { 0.0 } else { a / b }),
                Bin::Mod => each2(d, a, b, |a, b| if b == 0.0 { 0.0 } else { a - (a / b).floor() * b }),
                Bin::Pow => each2(d, a, b, |a, b| if b == 2.0 { a * a } else { exact::pow(a.max(0.0), b) }),
            },
        }
    }
}
/// Je Zeile `a`, wo `c` gilt, sonst `b`
pub fn select(d: &mut Lane, c: &Lane, a: &Lane, b: &Lane) {
    for (((d, c), a), b) in d.0.iter_mut().zip(&c.0).zip(&a.0).zip(&b.0) {
        *d = if *c != 0.0 { *a } else { *b };
    }
}
/// Für Bezüge: Vergleich der Bits, nicht der Zahlen
pub fn select_bits(d: &mut Lane, c: &Lane, a: &Lane, b: &Lane) {
    for (((d, c), a), b) in d.bits_mut().iter_mut().zip(&c.0).zip(a.bits()).zip(b.bits()) {
        *d = if *c != 0.0 { *a } else { *b };
    }
}

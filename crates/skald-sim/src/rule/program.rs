//! Das Ergebnis der Übersetzung: eine flache Liste von Schritten über Register zu je 256 Werten.
use super::math::{One, Two};

pub type Reg = u16;

/// Was eine Formel liefert
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    Num(Reg),
    /// Bezug auf ein Ding dieser Tabelle, `None` = `none`, passt überall
    Ref(Reg, Option<usize>),
    /// Richtung in der Ebene: x und z
    Dir(Reg, Reg),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clock {
    Dt,
    Time,
    Day,
    Hour,
    Year,
}
/// Zwei Ergebnisse stehen in `d` und `d + 1`
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Num(f32),
    Param(usize),
    Clock(Clock),
    /// Eigene Spalte, umgerechnet in eine Zahl
    Own(usize),
    /// Eigene Spalte, Bits wie sie sind: Bezüge
    OwnBits(usize),
    /// Kennung der eigenen Zeile
    Me,
    /// Mitte der Zelle, wenn die Zeilen Zellen sind
    CellX,
    CellZ,
    /// Nummer der Zelle unter der Zeile, als Bits
    Cell,
    /// Schicht in der Zelle `at`
    Layer {
        at: Reg,
        col: usize,
    },
    Around {
        at: Reg,
        col: usize,
    },
    Highest {
        at: Reg,
        col: usize,
    },
    /// Zwei Ergebnisse
    Slope {
        at: Reg,
        col: usize,
    },
    /// Spalte dessen, worauf ein Bezug zeigt
    Of {
        who: Reg,
        table: usize,
        col: usize,
    },
    OfBits {
        who: Reg,
        table: usize,
        col: usize,
    },
    Exists {
        who: Reg,
        table: usize,
    },
    One(One, Reg),
    Two(Two, Reg, Reg),
    Same(Reg, Reg),
    Select(Reg, Reg, Reg),
    SelectBits(Reg, Reg, Reg),
    Rand(u32),
    Noise(Reg, Reg, Reg),
    /// Anzahl im Umkreis, mit `col` die Summe dieser Spalte
    Near {
        table: usize,
        r: Reg,
        col: Option<usize>,
    },
    Nearest {
        table: usize,
        r: Reg,
        col: Option<usize>,
    },
    Total(usize),
    Distance {
        who: Reg,
        table: usize,
    },
    /// Zwei Ergebnisse
    Toward {
        who: Reg,
        table: usize,
    },
    Way(usize),
}
impl Op {
    /// So viele Register beschreibt der Schritt
    pub fn width(&self) -> u16 {
        if matches!(self, Op::Slope { .. } | Op::Toward { .. } | Op::Way(_)) { 2 } else { 1 }
    }
}
/// Mehrere Formeln, die sich gleiche Teile teilen
#[derive(Clone, Debug, Default)]
pub struct Program {
    pub steps: Vec<(Op, Reg)>,
    pub regs: Reg,
    pub outs: Vec<Val>,
    /// Tabellen, in denen nach Nachbarn gesucht wird, mit dem Umkreis, soweit er feststeht
    pub near: Vec<(usize, f32)>,
}

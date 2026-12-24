//! Prüfsummen: eine je Spalte, damit man sieht, was auseinanderläuft und nicht nur, dass es das tut.
use crate::{
    Sim,
    ground::LAYERS,
    table::{Data, Table},
};
use skald_work::gather;
use std::ops::Range;

/// Prüfsumme über einen Text, der nie ganz dasteht
pub(super) struct Fold(pub u64);
impl Default for Fold {
    fn default() -> Self {
        Self(0xCBF2_9CE4_8422_2325)
    }
}
impl Fold {
    fn eat(&mut self, b: &[u8]) {
        b.iter().for_each(|b| self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100_0000_01B3));
    }
    fn short(&self) -> u32 {
        (self.0 ^ self.0 >> 32) as u32
    }
}
impl std::fmt::Write for Fold {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.eat(s.as_bytes());
        Ok(())
    }
}
impl std::io::Write for Fold {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.eat(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
/// Die Summe hängt nicht davon ab, welcher Kern welche Zeilen nimmt
fn column(t: &Table, bits: impl Fn(usize) -> u32 + Sync) -> u32 {
    let live = t.live();
    let one = |r: usize| crate::chance::mix((bits(r) as u64) << 32 | r as u64) as u32;
    let part = |some: Range<usize>| some.filter(|r| live[*r] != 0).map(one).fold(0, u32::wrapping_add);
    gather(t.rows(), 8192, |some, out| out.push(part(some))).into_iter().fold(0, u32::wrapping_add)
}
/// Keine Zahl hat je nach Prozessor andere Bits
fn real(v: f32) -> u32 {
    if v.is_nan() { 1 } else { v.to_bits() }
}
pub(super) fn sums(s: &Sim) -> Vec<u32> {
    let mut out = vec![];
    for (k, t) in s.stage.tables.iter().enumerate() {
        out.push(column(t, |r| t.turns()[r] as u32));
        out.extend(t.cols.iter().skip(if k == 0 { LAYERS } else { 0 }).map(|c| match &c.data {
            Data::F(v) => column(t, |r| real(v[r])),
            Data::U(v) => column(t, |r| v[r]),
        }));
    }
    let text = |f: &dyn Fn(&mut Fold)| {
        let mut to = Fold::default();
        f(&mut to);
        to.short()
    };
    if let Some(f) = &s.factory {
        out.push(text(&|to| drop(serde_json::to_writer(to, &f.books))));
    }
    if let Some(t) = &s.town {
        out.push(text(&|f| drop(serde_json::to_writer(f, &t.books))));
        out.push(text(&|f| f.eat(&t.zones)));
        out.push(text(&|f| {
            let long: f32 = t.roads.live().map(|g| g.1.curve.len()).sum();
            drop(serde_json::to_writer(f, &(t.roads.version, t.roads.segs.len(), long)));
        }));
        out.push(text(&|f| drop(serde_json::to_writer(f, &t.traffic))));
    }
    out
}
/// Wie das heißt, was an dieser Stelle in [`sums`] steht
pub(super) fn name(s: &Sim, k: usize) -> String {
    let mut all = vec![];
    for (i, t) in s.stage.tables.iter().enumerate() {
        all.push(format!("which {} there are", t.name));
        all.extend(t.cols.iter().skip(if i == 0 { LAYERS } else { 0 }).map(|c| format!("{}.{}", t.name, c.name)));
    }
    all.extend(["the books", "the zones", "the streets", "the traffic"].map(String::from));
    all.into_iter().nth(k).unwrap_or_default()
}

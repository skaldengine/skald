//! Zeilen, wie sie bei einem Gast ankommen.
use super::{
    DAMAGED,
    part::{Of, Part},
};
use crate::{Sim, save::pack::Body};
use anyhow::{Result, ensure};

/// Eine Zeile, wie sie ankommt
pub(super) struct Row {
    pub row: usize,
    /// Belegung und ob es sie gibt, nur in den vorderen Teilen
    pub own: Option<u32>,
    pub vals: Vec<u32>,
}
/// Die Zeilen eines Teils. Keine liegt außerhalb
pub(super) fn read(s: &Sim, p: &Part, n: usize, body: &mut Body) -> Result<Vec<Row>> {
    let steps = body.column(n)?;
    let own = if p.is_first() { body.column(n)? } else { vec![] };
    let cols = (0..p.len()).map(|_| body.column(n)).collect::<Result<Vec<_>>>()?;
    let most = match p.of {
        Of::Rows { table, first: true } => s.stage.tables[table].most.min(crate::table::MOST),
        _ => p.rows(s),
    };
    let mut row = 0_usize;
    let one = |i: usize| {
        row = row.saturating_add(steps[i] as usize);
        ensure!(row < most, DAMAGED);
        Ok(Row { row, own: own.get(i).copied(), vals: cols.iter().map(|c| c[i]).collect() })
    };
    (0..n).map(one).collect()
}

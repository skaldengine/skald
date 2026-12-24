//! Was die Karte über Zellen eines `[[compute]]` geantwortet hat. Für ein Skript ist das eine Eingabe wie jede andere:
//! Sie kommt von außen, wann sie will, und steht deshalb mit in der Aufzeichnung.
use anyhow::{Context, Result};
use std::sync::Arc;

/// `None`: nichts Neues
pub type Cells = Option<Arc<[CellRead]>>;
/// So beginnt jede in einer Aufzeichnung: `cell:ripples:812=0.5;0;0;1`
pub(super) const MARK: &str = "cell:";

#[derive(Clone, Debug, PartialEq)]
pub struct CellRead {
    /// Name des Schritts
    pub step: Arc<str>,
    /// Nummer der Zelle, erst x, dann y, dann z
    pub cell: u32,
    pub value: [f32; 4],
}
pub(super) fn write(all: &Cells) -> String {
    let one = |c: &CellRead| {
        let [a, b, x, y] = c.value;
        format!(" {MARK}{}:{}={a};{b};{x};{y}", c.step, c.cell)
    };
    all.iter().flat_map(|a| a.iter()).map(one).collect()
}
/// `key`: hinter [`MARK`]
pub(super) fn read(key: &str, value: &str, at: &str) -> Result<CellRead> {
    let bad = || format!("{at}: '{MARK}{key}={value}' is not the content of a cell");
    let (step, cell) = key.split_once(':').with_context(bad)?;
    let all: Vec<f32> = value.split(';').map(|v| v.parse()).collect::<Result<_, _>>().with_context(bad)?;
    let value: [f32; 4] = all.try_into().ok().with_context(bad)?;
    Ok(CellRead { step: step.into(), cell: cell.parse().with_context(bad)?, value })
}

#[test]
fn cells_survive_a_recording() {
    let a = CellRead { step: "ripples".into(), cell: 812, value: [0.1, -2.5e-7, 0.0, 3.0] };
    let text = write(&Some(Arc::from([a.clone()])));
    let (k, v) = text.trim().strip_prefix(MARK).unwrap().split_once('=').unwrap();
    assert_eq!(read(k, v, "x:1").unwrap(), a);
    assert!(read("ripples", v, "x:1").is_err() && read(k, "1;2", "x:1").is_err());
    assert_eq!(write(&None), "");
}

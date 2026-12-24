//! Dieselbe Simulation auf mehreren Rechnern: Jeder rechnet alle Schritte selbst, und über die Leitung gehen nur die
//! Befehle. Eine Stadt mit hunderttausend Menschen kostet dort so viel wie eine mit zehn. Dafür muss überall dasselbe
//! herauskommen: [`Past`] schreibt beim Server die Befehle mit und in Abständen Prüfsummen, [`Book`] gibt beides
//! weiter und schickt Neuen einen Spielstand, [`Mate`] macht es beim Gast nach.
//!
//! Der andere Weg, bei dem nur einer rechnet, steht in [`crate::share`]. Beide gehen nebeneinander: Wer nicht mitkommt,
//! wechselt dorthin. Auch hier muss ein Paket nur sicher und in der Reihenfolge ankommen.
mod book;
mod mate;
mod past;
mod sums;

pub use book::Book;
pub use mate::Mate;
pub(crate) use past::Past;

use crate::{Sim, deed::Deed};
use serde::{Deserialize, Serialize};
use sums::Fold;

/// Woran ein solches Paket zu erkennen ist
const MAGIC: &[u8; 8] = b"skaldtg1";
/// Alle so viele Schritte eine Prüfsumme
const CHECK: u32 = 64;
/// Mehr packt ein Paket oder ein Spielstand nie aus
const LARGEST: usize = 1 << 30;
const DAMAGED: &str = "a message about the simulation is damaged";

/// Kommt dieses Paket von einem [`Book`]?
pub fn is_together(b: &[u8]) -> bool {
    b.starts_with(MAGIC)
}
/// Vorn in jedem Paket. Davor steht ein Stück des Spielstands, dahinter stehen die Werte aus [`Deed::Write`]
#[derive(Debug, Default, Serialize, Deserialize)]
struct Head {
    /// Wo der Server ist
    tick: u32,
    /// Bis hierhin sind alle Befehle dabei
    until: u32,
    speed: f32,
    paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start: Option<Start>,
    /// Nach welchem Schritt welcher Befehl kam
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    deeds: Vec<(u32, Deed)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sums: Vec<(u32, Vec<u32>)>,
    /// Abgelehnte Bitten: worum es ging und warum nicht
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    refused: Vec<(String, String)>,
}
/// Hier beginnt ein Spielstand
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Start {
    size: u32,
    /// Fingerabdruck der Beschreibung und des Programms
    files: u64,
}
/// Nur wer dieselben Regeln hat, kann mitrechnen, und nur mit demselben Programm
fn files(s: &Sim) -> u64 {
    use std::fmt::Write;
    let mut f = Fold::default();
    let _ = write!(f, "{} {:?}", env!("CARGO_PKG_VERSION"), s.desc);
    f.0
}

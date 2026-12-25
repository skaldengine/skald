//! Eine Simulation, die woanders gerechnet wird: [`Host`] schreibt für jeden Gast auf, was sich geändert hat, Nahes
//! zuerst und nie mehr, als die Leitung trägt. [`Guest`] zieht seine Tabellen danach und lässt die Uhr dazwischen
//! weiterlaufen. Wer unterwegs ist, kostet deshalb nur an jeder Kreuzung etwas: Der Weg dazwischen steht schon da.
//!
//! Weiß nichts von Verbindungen: Ein Paket muss sicher und in der Reihenfolge ankommen, das ist alles.
mod glide;
mod guest;
mod host;
mod news;
mod part;
mod row;
mod sound;
#[cfg(test)]
mod tests;
mod wish;

pub use guest::{Guest, Heard};
pub use host::{Host, Viewer};
pub(crate) use sound::sound;
pub use wish::{ASKS, Wish};

use crate::{Happening, Sim, series::Tail, table::Type};
use news::TownNews;
use serde::{Deserialize, Serialize};

/// Sekunden zwischen zwei Paketen
pub const EVERY: f32 = 0.2;
/// So weit läuft die Uhr eines Gastes nach: ein Paket und was es unterwegs schwankt
pub(crate) const BEHIND: f32 = EVERY + 0.15;
/// Mehr packt ein Paket nie aus
const LARGEST: usize = 64 << 20;
const DAMAGED: &str = "a message about the simulation is damaged";

/// Vorn in jedem Paket. Dahinter kommen die Spalten
#[derive(Debug, Default, Serialize, Deserialize)]
struct Head {
    tick: u32,
    speed: f32,
    paused: bool,
    /// Alles von vorn
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start: Option<Start>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    town: Option<TownNews>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    factory: Option<crate::factory::Books>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    params: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    series: Option<Tail>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    events: Vec<Happening>,
    /// Abgelehnte Bitten: worum es ging und warum nicht
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    refused: Vec<(String, String)>,
    /// Teil und Zahl seiner Zeilen
    lots: Vec<(u16, u32)>,
}
#[derive(Debug, Serialize, Deserialize)]
struct Start {
    seed: u64,
    /// Woran beide sehen, dass ihre Tabellen gleich aufgebaut sind
    shape: u64,
}
/// Fingerabdruck aller Tabellen und Spalten
fn shape(s: &Sim) -> u64 {
    let mut h = s.stage.ground.cells() as u64;
    let mut add = |t: &str| t.bytes().chain([0]).for_each(|b| h = (h ^ b as u64).wrapping_mul(0x100_0000_01B3));
    for t in &s.stage.tables {
        add(&t.name);
        for c in &t.cols {
            add(&c.name);
            if let Type::Choice(words) = &c.kind {
                words.iter().for_each(|w| add(w));
            }
        }
    }
    h
}

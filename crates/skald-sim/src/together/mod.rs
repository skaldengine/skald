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

const MAGIC: &[u8; 8] = b"skaldtg1";
const CHECK: u32 = 64;
const LARGEST: usize = 1 << 30;
const DAMAGED: &str = "a message about the simulation is damaged";

pub fn is_together(b: &[u8]) -> bool {
    b.starts_with(MAGIC)
}
#[derive(Debug, Default, Serialize, Deserialize)]
struct Head {
    tick: u32,
    until: u32,
    speed: f32,
    paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start: Option<Start>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    deeds: Vec<(u32, Deed)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sums: Vec<(u32, Vec<u32>)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    refused: Vec<(String, String)>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Start {
    size: u32,
    files: u64,
}
fn files(s: &Sim) -> u64 {
    use std::fmt::Write;
    let mut f = Fold::default();
    let _ = write!(f, "{} {:?}", env!("CARGO_PKG_VERSION"), s.desc);
    f.0
}

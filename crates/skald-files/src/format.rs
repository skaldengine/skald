//! Aufbau einer Paketdatei: Kopf (32 Byte), die Blöcke aller Einträge, zuletzt das Verzeichnis (JSON, zstd-gepackt).
//! Jede Paketdatei ist für sich lesbar. Ein Eintrag besteht aus Blöcken, die einzeln gepackt und geprüft sind, damit
//! auch ein Stück aus der Mitte schnell zu lesen ist. Passt ein Eintrag nicht in eine Datei, steht er stückweise in
//! mehreren, `at` sagt dann, wo sein Stück beginnt.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{io::Read, path::Path};
use twox_hash::XxHash3_64;

pub(crate) const MAGIC: &[u8; 8] = b"SKALDPK1";
pub(crate) const HEAD: u64 = 32;
/// So viele Bytes einer Datei stecken in einem Block
pub const BLOCK: usize = 256 << 10;

/// Eine Datei des Spiels, oder ein Stück davon, in dieser Paketdatei
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Entry {
    /// Pfad im Ordner des Spiels, mit `/`
    pub path: String,
    /// Größe der ganzen Datei
    #[serde(default)]
    pub size: u64,
    /// Fingerabdruck der ganzen Datei
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hash: String,
    /// Hier beginnt das Stück in der Datei
    #[serde(default, skip_serializing_if = "zero")]
    pub at: u64,
    /// Ab hier liegen die Blöcke in der Paketdatei, lückenlos
    #[serde(default)]
    pub offset: u64,
    /// Je Block: gespeicherte Länge und Prüfsumme. Ist er so lang wie sein Inhalt, ist er nicht gepackt.
    #[serde(default)]
    pub blocks: Vec<(u32, u64)>,
    /// Die Datei gibt es nicht mehr, nur in Flicken
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
}
fn zero(n: &u64) -> bool {
    *n == 0
}
impl Entry {
    /// Platz in der Paketdatei
    pub fn stored(&self) -> u64 {
        self.blocks.iter().map(|b| b.0 as u64).sum()
    }
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Index {
    pub block: u32,
    pub entries: Vec<Entry>,
}

pub(crate) fn sum(b: &[u8]) -> u64 {
    XxHash3_64::oneshot(b)
}

/// Kopf: Kennung, Ort, Länge und Prüfsumme des Verzeichnisses
pub(crate) struct Head {
    pub offset: u64,
    pub len: u64,
    pub sum: u64,
}
impl Head {
    pub fn bytes(&self) -> [u8; HEAD as usize] {
        let mut b = [0; HEAD as usize];
        b[..8].copy_from_slice(MAGIC);
        for (i, v) in [self.offset, self.len, self.sum].iter().enumerate() {
            b[8 + i * 8..16 + i * 8].copy_from_slice(&v.to_le_bytes());
        }
        b
    }
    pub fn parse(b: &[u8; HEAD as usize]) -> Result<Self> {
        ensure!(b.starts_with(MAGIC), "not a Skald pack file");
        let n = |i: usize| u64::from_le_bytes(b[8 + i * 8..16 + i * 8].try_into().unwrap());
        Ok(Self { offset: n(0), len: n(1), sum: n(2) })
    }
}
/// Beginnt die Datei wie ein Paket?
pub fn is_pack(p: &Path) -> bool {
    let mut b = [0; 8];
    std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == MAGIC
}

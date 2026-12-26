use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{io::Read, path::Path};
use twox_hash::XxHash3_64;

pub(crate) const MAGIC: &[u8; 8] = b"SKALDPK1";
pub(crate) const HEAD: u64 = 32;
pub const BLOCK: usize = 256 << 10;
pub(crate) const LARGEST: u32 = 16 << 20;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Entry {
    pub path: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hash: String,
    #[serde(default, skip_serializing_if = "zero")]
    pub at: u64,
    #[serde(default)]
    pub offset: u64,
    #[serde(default)]
    pub blocks: Vec<(u32, u64)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gone: bool,
}
fn zero(n: &u64) -> bool {
    *n == 0
}
impl Entry {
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
pub fn is_pack(p: &Path) -> bool {
    let mut b = [0; 8];
    std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == MAGIC
}

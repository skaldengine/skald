//! Bibliotheken (`motions/<name>.skmo`): viele Aufnahmen für ein Skelett in einer Datei.
use super::{Skeleton, Take};
use crate::packed;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Read, path::Path, sync::Arc};

pub const LIBRARY_VERSION: u32 = 1;

#[derive(Clone, Debug)]
pub struct Library {
    pub skeleton: Arc<Skeleton>,
    pub takes: BTreeMap<String, Arc<Take>>,
}
#[derive(Serialize, Deserialize)]
struct Head {
    version: u32,
    skeleton: Skeleton,
    takes: Vec<Take>,
    /// Je Aufnahme die Zahl der Blöcke und Bytes
    sizes: Vec<[usize; 2]>,
}

impl Library {
    pub fn new(s: Skeleton) -> Self {
        Self { skeleton: Arc::new(s), takes: BTreeMap::new() }
    }
    pub fn add(&mut self, t: Take) {
        self.takes.insert(t.name.clone(), Arc::new(t));
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let takes: Vec<Take> = self.takes.values().map(|t| (**t).clone()).collect();
        let sizes = takes.iter().map(|t| [t.blocks.len(), t.data.len()]).collect();
        let mut parts: Vec<&[u8]> = vec![];
        for t in &takes {
            parts.push(bytemuck::cast_slice(&t.way));
            parts.push(&t.down);
            parts.push(bytemuck::cast_slice(&t.blocks));
            parts.push(&t.data);
            parts.push(bytemuck::cast_slice(&t.places));
        }
        let skeleton = (*self.skeleton).clone();
        packed::save(path, 9, &Head { version: LIBRARY_VERSION, skeleton, takes: takes.clone(), sizes }, &parts)
    }
    pub fn load(path: &Path) -> Result<Self> {
        Self::read(path).with_context(|| format!("{}", path.display()))
    }
    fn read(path: &Path) -> Result<Self> {
        let (mut z, head) = packed::open(path)?;
        let v: serde_json::Value = serde_json::from_slice(&head)?;
        ensure!(
            v["version"] == LIBRARY_VERSION,
            "outdated format, version {} instead of {LIBRARY_VERSION}. Import it again",
            v["version"]
        );
        let h: Head = serde_json::from_value(v)?;
        ensure!(h.sizes.len() == h.takes.len() && !h.skeleton.is_empty(), "the file is damaged");
        let mut takes = BTreeMap::new();
        for (mut t, [blocks, data]) in h.takes.into_iter().zip(h.sizes) {
            let sound = t.frames > 1 && t.frames < 1 << 24 && t.bones == h.skeleton.len() && data < 1 << 30;
            ensure!(sound && blocks == (t.frames - 1).div_ceil(super::bits::BLOCK), "the file is damaged");
            t.way = vec![[0.0; 3]; t.frames];
            t.down = vec![0; t.frames];
            t.blocks = vec![0; blocks];
            t.data = vec![0; data];
            z.read_exact(bytemuck::cast_slice_mut(&mut t.way))?;
            z.read_exact(&mut t.down)?;
            z.read_exact(bytemuck::cast_slice_mut(&mut t.blocks))?;
            z.read_exact(&mut t.data)?;
            t.places = vec![[0.0; 14]; if t.things == [false; 2] { 0 } else { t.frames }];
            z.read_exact(bytemuck::cast_slice_mut(&mut t.places))?;
            takes.insert(t.name.clone(), Arc::new(t));
        }
        Ok(Self { skeleton: Arc::new(h.skeleton), takes })
    }
    /// Eine Aufnahme, Fehler nennen ähnliche
    pub fn take(&self, n: &str) -> Result<Arc<Take>> {
        self.takes.get(n).cloned().with_context(|| {
            let all: Vec<&String> = self.takes.keys().collect();
            format!("the motion '{n}' is missing. Available: {all:?}")
        })
    }
}

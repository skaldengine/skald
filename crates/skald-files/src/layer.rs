use crate::{
    Entry,
    pack::{Pack, file_name},
};
use anyhow::{Result, anyhow, ensure};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, OnceLock},
};

pub(crate) struct At {
    pub pack: u32,
    pub offset: u64,
    pub len: u32,
    pub sum: u64,
}
pub struct File {
    pub size: u64,
    pub hash: String,
    pub(crate) block: u32,
    pub(crate) blocks: Vec<At>,
    pub(crate) packs: Arc<Vec<Pack>>,
}
impl File {
    pub(crate) fn block_size(&self) -> u64 {
        self.block as u64
    }
    pub(crate) fn len(&self, i: usize) -> usize {
        (self.size - i as u64 * self.block_size()).min(self.block_size()) as usize
    }
    pub fn stored(&self) -> u64 {
        self.blocks.iter().map(|b| b.len as u64).sum()
    }
}

#[derive(Default)]
pub(crate) struct Layer {
    pub packs: Arc<Vec<Pack>>,
    files: BTreeMap<String, Option<File>>,
    lower: HashMap<String, String>,
    pub next: OnceLock<Box<Layer>>,
}
impl Layer {
    pub fn new(list: Vec<(Pack, Vec<Entry>)>) -> Result<Self> {
        let (packs, entries): (Vec<_>, Vec<_>) = list.into_iter().unzip();
        let packs = Arc::new(packs);
        let mut files = BTreeMap::new();
        for (i, entries) in entries.into_iter().enumerate() {
            for e in entries {
                add(&mut files, &packs, i, e)
                    .ok_or_else(|| anyhow!("{} does not fit the pack files before it", file_name(&packs[i].path)))?;
            }
        }
        for (n, f) in files.iter().filter_map(|(n, f)| Some((n, f.as_ref()?))) {
            let whole = f.blocks.len() as u64 == f.size.div_ceil(f.block_size());
            ensure!(whole, "The rest of {n} is missing. {}", packs.first().map_or("", |p| p.help));
        }
        let named = |there: bool| files.iter().filter(move |f| f.1.is_some() == there).map(|f| f.0);
        let lower = named(false).chain(named(true)).map(|k| (k.to_lowercase(), k.clone())).collect();
        Ok(Self { packs, files, lower, next: OnceLock::new() })
    }
    pub fn get(&self, n: &str) -> Option<Option<&File>> {
        self.files.get(n).map(Option::as_ref)
    }
    pub fn any_case(&self, n: &str) -> Option<Option<&File>> {
        self.get(self.lower.get(&n.to_lowercase())?)
    }
    pub fn under(&self, pre: &str) -> impl Iterator<Item = (&String, &File)> {
        let from = self.files.range::<str, _>((std::ops::Bound::Included(pre), std::ops::Bound::Unbounded));
        from.take_while(move |(k, _)| k.starts_with(pre)).filter_map(|(k, f)| Some((k, f.as_ref()?)))
    }
}
fn add(files: &mut BTreeMap<String, Option<File>>, packs: &Arc<Vec<Pack>>, i: usize, e: Entry) -> Option<()> {
    if e.gone {
        files.insert(e.path, None);
        return Some(());
    }
    let (block, mut offset) = (packs[i].block, e.offset);
    let new = e.blocks.iter().map(|&(len, sum)| {
        let a = At { pack: i as u32, offset, len, sum };
        offset += len as u64;
        a
    });
    if e.at > 0 {
        let f = files.get_mut(&e.path)?.as_mut()?;
        let fits = f.hash == e.hash && f.block == block && f.blocks.len() as u64 * block as u64 == e.at;
        return fits.then(|| f.blocks.extend(new));
    }
    let blocks = new.collect();
    files.insert(e.path, Some(File { size: e.size, hash: e.hash, block, blocks, packs: packs.clone() }));
    Some(())
}

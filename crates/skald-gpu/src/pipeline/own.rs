use super::{Pipelines, ShaderPaths, shader::entries};
use anyhow::{Context, Result, ensure};
use ash::vk;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    sync::Arc,
};

pub const OWN: &str = "own/";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chosen {
    pub file: &'static str,
    pub knows: u128,
}
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Own {
    pub files: BTreeMap<String, PathBuf>,
    pub made: BTreeMap<String, String>,
    pub twins: BTreeMap<String, String>,
    pub chosen: Option<Chosen>,
    pub ground: Option<Chosen>,
}
impl Own {
    fn dir(&self) -> String {
        let mut h = DefaultHasher::new();
        self.made.hash(&mut h);
        format!("own_{:016x}", h.finish())
    }
}

impl Pipelines {
    pub fn set_own(&mut self, own: Own) -> Arc<Own> {
        std::mem::replace(&mut self.make.paths.own, Arc::new(own))
    }
    pub fn restore_own(&mut self, own: Arc<Own>) {
        self.make.paths.own = own;
    }
    pub fn own(&self) -> &Own {
        &self.make.paths.own
    }
    pub fn paths(&self) -> &ShaderPaths {
        &self.make.paths
    }
}
impl ShaderPaths {
    pub(super) fn real<'a>(&'a self, file: &'a str, entry: &str) -> &'a str {
        let t = &self.own.twins;
        if t.is_empty() {
            return file;
        }
        t.get(&format!("{file}:{entry}")).or_else(|| t.get(file)).map_or(file, |s| s)
    }
    pub fn is_shipped(&self, file: &str, entries: &[&str]) -> bool {
        let there = |hash, e: &&str| skald_files::exists(self.spv(file, e, hash));
        self.source_hash(file).is_ok_and(|hash| entries.iter().all(|e| there(hash, e)))
    }
    pub(super) fn gone(&self, file: &str) -> bool {
        if let Some(n) = file.strip_prefix(OWN) {
            return !self.own.files.contains_key(n);
        }
        file.starts_with("own_") && !self.own.made.contains_key(file) && !skald_files::exists(self.src.join(file))
    }
    pub fn prove(&self, file: &str) -> Result<()> {
        let (list, hash) = (entries(&self.text(file)?), self.source_hash(file)?);
        ensure!(!list.is_empty(), "{file} has no entry point");
        list.iter().try_for_each(|(stage, e)| self.code(file, e, *stage, hash).map(drop))
    }
    pub fn prove_as(&self, file: &str, list: &[(&str, vk::ShaderStageFlags)]) -> Result<()> {
        let hash = self.source_hash(file)?;
        list.iter().try_for_each(|(e, stage)| self.code(file, e, *stage, hash).map(drop))
    }
    pub(super) fn unpack(&self) -> Result<PathBuf> {
        let dir = self.spirv.join(self.own.dir());
        std::fs::create_dir_all(&dir)?;
        for (name, text) in &self.own.made {
            let to = dir.join(name);
            if to.exists() {
                continue;
            }
            let tmp = to.with_extension(format!("{}-{:?}.tmp", std::process::id(), std::thread::current().id()));
            std::fs::write(&tmp, text).with_context(|| format!("{} cannot be written", tmp.display()))?;
            if std::fs::rename(&tmp, &to).is_err() {
                std::fs::remove_file(&tmp).ok();
            }
        }
        Ok(dir)
    }
}

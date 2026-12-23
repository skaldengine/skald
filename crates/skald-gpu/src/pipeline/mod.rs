//! Alle Pipelines der Engine: anmelden, nachschlagen und bei geänderten Shadern ersetzen.
mod build;
mod desc;
mod shader;

pub use desc::{Blend, Kind, PipeDesc};

use crate::Gpu;
use anyhow::{Result, anyhow};
use ash::vk;
use rayon::prelude::*;
use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pipe(usize);

/// Woher die Shader kommen
#[derive(Clone)]
pub struct ShaderPaths {
    /// Ordner der Quelltexte
    pub src: PathBuf,
    /// Ordner der übersetzten Shader
    pub spirv: PathBuf,
    /// Hier merkt sich der Treiber fertige Pipelines
    pub driver: PathBuf,
    pub slangc: PathBuf,
}

/// Alle Pipelines der Engine. Werden beim Start komplett gebaut, damit im Spiel nichts ruckelt,
/// und im Dev-Modus bei Shader-Änderungen einzeln ersetzt.
pub struct Pipelines {
    gpu: Arc<Gpu>,
    paths: ShaderPaths,
    descs: Vec<PipeDesc>,
    raw: Vec<(u64, vk::Pipeline)>,
    vk_cache: vk::PipelineCache,
}

impl Pipelines {
    pub fn new(gpu: &Arc<Gpu>, paths: ShaderPaths) -> Result<Self> {
        let blob = std::fs::read(&paths.driver).unwrap_or_default();
        let vk_cache = unsafe {
            gpu.dev.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default().initial_data(&blob), None)?
        };
        Ok(Self { gpu: gpu.clone(), paths, descs: vec![], raw: vec![], vk_cache })
    }
    pub fn add(&mut self, d: PipeDesc) -> Pipe {
        self.descs.push(d);
        self.raw.push((0, vk::Pipeline::null()));
        Pipe(self.descs.len() - 1)
    }
    pub fn compute(&mut self, file: &'static str, entry: &'static str) -> Pipe {
        self.add(PipeDesc::compute(file, entry))
    }
    pub fn count(&self) -> usize {
        self.descs.len()
    }
    pub fn get(&self, p: Pipe) -> vk::Pipeline {
        self.raw[p.0].1
    }

    /// Baut alles Neue oder Geänderte. Bei Fehlern bleibt der letzte funktionierende Stand aktiv.
    pub fn refresh(&mut self) -> Result<Vec<&'static str>> {
        let mut hashes = HashMap::new();
        for d in &self.descs {
            if !hashes.contains_key(d.file) {
                hashes.insert(d.file, self.source_hash(d.file)?);
            }
        }
        let todo: Vec<(usize, u64)> = self
            .descs
            .iter()
            .enumerate()
            .filter_map(|(i, d)| (self.raw[i].0 != hashes[d.file]).then_some((i, hashes[d.file])))
            .collect();
        let this = &*self;
        crate::LOAD.begin(1, todo.len());
        let done: Vec<_> = todo
            .par_iter()
            .map(|&(i, h)| {
                let p = this.build(&this.descs[i], h);
                crate::LOAD.step();
                (i, h, p)
            })
            .collect();
        let mut errs = BTreeSet::new();
        let mut names = vec![];
        for (i, h, r) in done {
            match r {
                Ok(p) => {
                    if self.raw[i].1 != vk::Pipeline::null() {
                        self.gpu.destroy_pipeline(self.raw[i].1);
                    }
                    self.raw[i] = (h, p);
                    self.gpu.name_pipe(p, self.descs[i].name);
                    names.push(self.descs[i].name);
                }
                Err(e) => {
                    errs.insert(format!("{e:#}"));
                }
            }
        }
        if !names.is_empty() {
            unsafe {
                if let Ok(b) = self.gpu.dev.get_pipeline_cache_data(self.vk_cache) {
                    let p = &self.paths.driver;
                    p.parent().map(std::fs::create_dir_all);
                    let _ = std::fs::write(p, b);
                }
            }
        }
        if errs.is_empty() { Ok(names) } else { Err(anyhow!(errs.into_iter().collect::<Vec<_>>().join("\n"))) }
    }
}

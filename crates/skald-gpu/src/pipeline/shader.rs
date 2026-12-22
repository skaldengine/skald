//! Slang-Shader übersetzen. Das Ergebnis liegt unter dem Fingerabdruck seines Quelltexts im Cache.
use super::Pipelines;
use anyhow::{Context, Result, anyhow, ensure};
use ash::vk;
use std::{
    collections::BTreeSet,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
};

impl Pipelines {
    pub(super) fn source_hash(&self, file: &str) -> Result<u64> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![file.to_string()];
        let mut h = std::hash::DefaultHasher::new();
        while let Some(f) = stack.pop() {
            if !seen.insert(f.clone()) {
                continue;
            }
            let src = std::fs::read_to_string(self.dir.join(&f)).with_context(|| format!("shader '{f}' is missing"))?;
            src.hash(&mut h);
            for l in src.lines() {
                if let Some(r) = l.trim().strip_prefix("#include \"") {
                    stack.push(r.trim_end_matches('"').to_string());
                }
            }
        }
        Ok(h.finish() | 1)
    }

    fn spv(&self, file: &str, entry: &str, hash: u64) -> PathBuf {
        self.cache.join(format!("{}_{entry}_{hash:016x}.spv", file.trim_end_matches(".slang")))
    }
    /// Übersetzte Shader zum jetzigen Stand, zum Ausliefern.
    pub fn files(&self) -> Result<Vec<PathBuf>> {
        let mut v = BTreeSet::new();
        for d in &self.descs {
            let h = self.source_hash(d.file)?;
            v.extend(d.entries.iter().map(|(e, _)| self.spv(d.file, e, h)));
        }
        Ok(v.into_iter().collect())
    }
    /// Übersetzter Shader, aus dem Cache oder frisch.
    pub(super) fn spirv(&self, file: &str, entry: &str, stage: vk::ShaderStageFlags, hash: u64) -> Result<Vec<u32>> {
        let out = self.spv(file, entry, hash);
        if !out.exists() {
            self.compile(file, entry, stage, &out)?;
        }
        Ok(ash::util::read_spv(&mut std::fs::File::open(out)?)?)
    }
    fn compile(&self, file: &str, entry: &str, stage: vk::ShaderStageFlags, out: &Path) -> Result<()> {
        let st = match stage {
            vk::ShaderStageFlags::COMPUTE => "compute",
            vk::ShaderStageFlags::MESH_EXT => "mesh",
            vk::ShaderStageFlags::TASK_EXT => "amplification",
            vk::ShaderStageFlags::VERTEX => "vertex",
            _ => "fragment",
        };
        // Zwei Pipelines können denselben Eintrag gleichzeitig übersetzen, jede schreibt in ihre eigene Datei
        static NR: AtomicU32 = AtomicU32::new(0);
        let tmp = out.with_extension(format!("{}-{}.tmp", std::process::id(), NR.fetch_add(1, Ordering::Relaxed)));
        let r = Command::new(&self.slangc)
            .arg(self.dir.join(file))
            .args(["-entry", entry, "-stage", st, "-target", "spirv", "-profile", "spirv_1_6", "-O2"])
            .args(["-matrix-layout-column-major", "-fvk-use-scalar-layout", "-fvk-use-entrypoint-name"])
            .args(["-default-image-format-unknown", "-warnings-disable", "39001,41012,39029,30856,41017"])
            .arg("-I")
            .arg(&self.dir)
            .arg("-o")
            .arg(&tmp)
            .output()
            .with_context(|| {
                format!(
                    "The shader compiler slangc could not be started ({}).\n\
                         Set it up once with scripts/setup.ps1 (Windows) or scripts/setup.sh (Linux). \
                         To use your own slangc, set the environment variable SKALD_SLANGC.",
                    self.slangc.display()
                )
            })?;
        if !r.status.success() {
            return Err(anyhow!(
                "{file} [{entry}]\n{}{}",
                String::from_utf8_lossy(&r.stdout),
                String::from_utf8_lossy(&r.stderr)
            ));
        }
        if let Err(e) = std::fs::rename(&tmp, out) {
            std::fs::remove_file(&tmp).ok();
            ensure!(out.exists(), "{} could not be written: {e}", out.display());
        }
        Ok(())
    }
}

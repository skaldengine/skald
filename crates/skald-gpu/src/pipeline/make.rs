//! Womit eine Pipeline entsteht, und das Gedächtnis des Treibers. Jeder Thread, der übersetzt, hat seine eigene Ausgabe.
use super::{PipeDesc, ShaderPaths, build::Built, cold};
use crate::Gpu;
use anyhow::Result;
use ash::vk;
use parking_lot::RwLock;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Clone)]
pub(super) struct Maker {
    pub gpu: Arc<Gpu>,
    pub paths: ShaderPaths,
    pub cache: Arc<Cache>,
}
/// Was der Treiber schon übersetzt hat
pub(super) struct Cache {
    gpu: Arc<Gpu>,
    pub raw: vk::PipelineCache,
    /// So groß war es zuletzt auf der Platte
    stored: AtomicUsize,
    /// Wer übersetzt, liest. Wer aufhebt, schreibt: Vulkan erlaubt beides zugleich, der Treiber von Intel stürzt dabei
    /// ab (Arc, 101.9150)
    pub busy: RwLock<()>,
}
impl Drop for Cache {
    fn drop(&mut self) {
        unsafe { self.gpu.dev.destroy_pipeline_cache(self.raw, None) };
    }
}
impl Cache {
    /// Ein leeres, ohne Platz auf der Karte
    pub fn none(gpu: &Arc<Gpu>) -> Self {
        Self { gpu: gpu.clone(), raw: vk::PipelineCache::null(), stored: AtomicUsize::new(0), busy: RwLock::new(()) }
    }
    pub fn read(gpu: &Arc<Gpu>, paths: &ShaderPaths) -> Result<Self> {
        let blob = if cold::forgets() { vec![] } else { std::fs::read(&paths.driver).unwrap_or_default() };
        let ci = vk::PipelineCacheCreateInfo::default().initial_data(&blob);
        let raw = unsafe { gpu.dev.create_pipeline_cache(&ci, None)? };
        Ok(Self { gpu: gpu.clone(), raw, stored: blob.len().into(), busy: RwLock::new(()) })
    }
    fn size(&self) -> Result<usize, vk::Result> {
        let (get, mut n) = (self.gpu.dev.fp_v1_0().get_pipeline_cache_data, 0);
        unsafe { get(self.gpu.dev.handle(), self.raw, &mut n, std::ptr::null_mut()).result_with_success(n) }
    }
    /// Kennt der Treiber von hier noch nichts? Beim ersten Start, und nachdem jemand ihn erneuert hat: Altes nimmt er
    /// dann nicht an
    pub fn is_new(&self) -> bool {
        self.size().is_ok_and(|n| n < 4096)
    }
    /// Für den nächsten Start aufheben. Übersetzt gerade noch jemand, hebt der es danach auf. Kam nichts dazu, bleibt die
    /// Datei: Es sind Dutzende MB, und Neues macht sie immer größer
    pub fn keep(&self, paths: &ShaderPaths) {
        let Some(_alone) = self.busy.try_write().filter(|_| !cold::measuring()) else { return };
        let Ok(size) = self.size() else { return };
        if size == self.stored.load(Ordering::Relaxed) {
            return;
        }
        let Ok(b) = (unsafe { self.gpu.dev.get_pipeline_cache_data(self.raw) }) else { return };
        self.stored.store(b.len(), Ordering::Relaxed);
        let p = &paths.driver;
        p.parent().map(std::fs::create_dir_all);
        // Erst daneben: Eine halbe Datei nach einem Absturz ließe den Treiber alles neu übersetzen
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, b).and_then(|_| std::fs::rename(&tmp, p)).is_err() {
            std::fs::remove_file(&tmp).ok();
        }
    }
}
impl Maker {
    /// Fingerabdruck einer Pipeline aus denen ihrer Dateien, nie null. `files` merkt sich, was schon gelesen ist
    pub fn print(&self, d: &PipeDesc, files: &mut HashMap<String, u64>) -> Result<u64> {
        let mut all = 0u64;
        for (e, _) in &d.entries {
            let file = self.paths.real(d.file, e);
            if !files.contains_key(file) {
                files.insert(file.into(), self.paths.source_hash(file)?);
            }
            all = all.rotate_left(1) ^ files[file];
        }
        Ok(all | 1)
    }
    pub fn free(&self, b: Built) {
        match b {
            Built::Plain(p) => self.gpu.destroy_pipeline(p),
            Built::Rays(r) => {
                self.gpu.destroy_pipeline(r.raw);
                self.gpu.destroy_buffer(r.table);
            }
            Built::Skipped => {}
        }
    }
}

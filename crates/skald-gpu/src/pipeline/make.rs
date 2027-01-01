use super::{PipeDesc, ShaderPaths, at_work::AtWork, build::Built, care::Care, cold, once::Once, stored::programs};
use crate::Gpu;
use anyhow::{Context, Result};
use ash::vk;
use parking_lot::{Mutex, RwLock};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

const SHORT: Duration = Duration::from_secs(1);
const PATIENCE: Duration = Duration::from_secs(1);
static OPEN: Mutex<Vec<Weak<Cache>>> = Mutex::new(vec![]);

#[derive(Clone)]
pub(super) struct Maker {
    pub gpu: Arc<Gpu>,
    pub paths: ShaderPaths,
    pub cache: Arc<Cache>,
    pub care: Arc<Care>,
}
pub(super) struct Cache {
    gpu: Arc<Gpu>,
    pub raw: vk::PipelineCache,
    file: PathBuf,
    stored: Mutex<(usize, Instant)>,
    pub busy: RwLock<()>,
    pub answers: AtomicBool,
    told: AtomicBool,
    pub now: Once<(PipeDesc, u64)>,
}
impl Drop for Cache {
    fn drop(&mut self) {
        unsafe { self.gpu.dev.destroy_pipeline_cache(self.raw, None) };
    }
}
impl Cache {
    fn with(gpu: &Arc<Gpu>, raw: vk::PipelineCache, file: PathBuf, size: usize) -> Self {
        let (stored, busy) = (Mutex::new((size, Instant::now())), RwLock::new(()));
        let (answers, told) = (AtomicBool::new(size == 0), AtomicBool::new(false));
        Self { gpu: gpu.clone(), raw, file, stored, busy, answers, told, now: Once::default() }
    }
    pub fn none(gpu: &Arc<Gpu>) -> Self {
        Self::with(gpu, vk::PipelineCache::null(), PathBuf::new(), 0)
    }
    pub fn read(gpu: &Arc<Gpu>, (file, forget): (PathBuf, bool)) -> Result<Arc<Self>> {
        let blob = if forget || cold::forgets() { vec![] } else { std::fs::read(&file).unwrap_or_default() };
        let mut ci = vk::PipelineCacheCreateInfo::default();
        if !blob.is_empty() {
            ci = ci.initial_data(&blob);
        }
        let raw = unsafe { gpu.dev.create_pipeline_cache(&ci, None)? };
        let new = Arc::new(Self::with(gpu, raw, file, blob.len()));
        let mut open = OPEN.lock();
        open.retain(|c| c.strong_count() > 0);
        open.push(Arc::downgrade(&new));
        Ok(new)
    }
    fn size(&self) -> Result<usize, vk::Result> {
        let (get, mut n) = (self.gpu.dev.fp_v1_0().get_pipeline_cache_data, 0);
        unsafe { get(self.gpu.dev.handle(), self.raw, &mut n, std::ptr::null_mut()).result_with_success(n) }
    }
    pub fn is_new(&self) -> bool {
        let new = self.busy.try_write().is_some_and(|_alone| self.size().is_ok_and(|n| n < 4096));
        self.answers.fetch_or(new, Relaxed);
        new
    }
    pub fn keep(&self) {
        if let Some(_alone) = self.busy.try_write() {
            self.write();
        }
    }
    pub fn take_in(&self, own: vk::PipelineCache, took: Duration) {
        let Some(_alone) = self.busy.try_write_for(PATIENCE).filter(|_| self.raw != vk::PipelineCache::null()) else {
            return;
        };
        if let Err(e) = unsafe { self.gpu.dev.merge_pipeline_caches(self.raw, &[own]) } {
            log::debug!("a pipeline is not kept for the next start: {e}");
        }
        if is_due(took, self.stored.lock().1.elapsed()) {
            self.write();
        }
    }
    fn write(&self) {
        let _work = AtWork::on("storing all programs for the next start".into());
        let mut stored = self.stored.lock();
        let Ok(size) = self.size() else { return };
        if cold::measuring() || size == stored.0 {
            return;
        }
        let all = programs(&self.gpu.dev, self.raw);
        *stored = (if all.is_ok() { size } else { stored.0 }, Instant::now());
        if let Err(e) = put(&self.file, all)
            && !self.told.swap(true, Relaxed)
        {
            log::warn!("What the graphics driver made is not kept for the next start, it makes it again then: {e:#}");
        }
    }
}
fn put(file: &Path, all: Result<Vec<u8>, vk::Result>) -> Result<()> {
    let all = all.context("it does not hand it over completely")?;
    file.parent().map(std::fs::create_dir_all);
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, all).and_then(|()| std::fs::rename(&tmp, file)).inspect_err(|_| {
        std::fs::remove_file(&tmp).ok();
    })?;
    Ok(())
}
fn is_due(took: Duration, since: Duration) -> bool {
    took.max(since) >= SHORT
}
pub fn keep_pipelines() {
    let all: Vec<_> = OPEN.lock().iter().filter_map(Weak::upgrade).collect();
    all.iter().for_each(|c| c.keep());
}

impl Maker {
    pub fn print(&self, d: &PipeDesc, files: &mut HashMap<String, u64>) -> Result<u64> {
        for (e, _) in &d.entries {
            let file = self.paths.real(d.file, e);
            if !files.contains_key(file) {
                files.insert(file.into(), self.paths.source_hash(file)?);
            }
        }
        Ok(self.sum(d, files))
    }
    pub fn sum(&self, d: &PipeDesc, files: &HashMap<String, u64>) -> u64 {
        let all = d.entries.iter().fold(0u64, |all, (e, _)| all.rotate_left(1) ^ files[self.paths.real(d.file, e)]);
        all | 1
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

#[test]
fn half_of_the_programs_never_replaces_what_is_kept() {
    let dir = std::env::temp_dir().join(format!("skald_put_{}", std::process::id()));
    let file = dir.join("pipelines.bin");
    put(&file, Ok(vec![1, 2, 3])).unwrap();
    let why = put(&file, Err(vk::Result::INCOMPLETE)).unwrap_err();
    assert!(format!("{why:#}").starts_with("it does not hand it over completely"), "{why:#}");
    assert_eq!(std::fs::read(&file).unwrap(), [1, 2, 3]);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "nothing else lies beside it");
    std::fs::remove_dir_all(&dir).ok();
}
#[test]
fn a_long_program_is_stored_at_once_and_short_ones_together() {
    let ms = Duration::from_millis;
    assert!(is_due(ms(1200), ms(0)) && is_due(ms(5), ms(1000)));
    assert!(!is_due(ms(5), ms(300)));
}

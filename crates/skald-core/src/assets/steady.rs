use super::Assets;
use anyhow::Result;
use skald_render::{MaterialDesc, ShaderFile};
use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

type Slot<T> = Mutex<Option<Arc<T>>>;

#[derive(Default)]
pub(crate) struct Steady {
    materials: Slot<Vec<(String, MaterialDesc)>>,
    shaders: Slot<Vec<ShaderFile>>,
    over: AtomicBool,
}
#[must_use = "the lists are held only as long as this lives"]
pub struct Hold(Option<Arc<Steady>>);
impl Drop for Hold {
    fn drop(&mut self) {
        self.0.iter().for_each(|s| s.over.store(true, Ordering::Release));
    }
}
fn once<T: Clone>(slot: &Slot<T>, read: impl FnOnce() -> Result<T>) -> Result<T> {
    let mut kept = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let all = match &*kept {
        Some(all) => all.clone(),
        None => kept.insert(Arc::new(read()?)).clone(),
    };
    drop(kept);
    Ok(T::clone(&all))
}

impl Assets {
    pub fn steadied(self) -> Self {
        Self { steady: Some(Default::default()), ..self }
    }
    pub(crate) fn steady_with(&self, all: &Arc<Steady>) -> Self {
        let mut a = self.clone();
        if a.lists().is_none() {
            a.steady = Some(all.clone());
        }
        a
    }
    pub fn hold_lists(&mut self) -> Hold {
        if self.lists().is_some() {
            return Hold(None);
        }
        let all = Arc::<Steady>::default();
        self.steady = Some(all.clone());
        Hold(Some(all))
    }
    pub(super) fn forget_lists(&self) {
        if let Some(s) = self.lists() {
            *s.materials.lock().unwrap_or_else(PoisonError::into_inner) = None;
            *s.shaders.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
    }
    fn lists(&self) -> Option<&Steady> {
        self.steady.as_deref().filter(|s| !s.over.load(Ordering::Acquire))
    }
    pub fn materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        self.lists().map_or_else(|| self.read_materials(), |s| once(&s.materials, || self.read_materials()))
    }
    pub fn shaders(&self) -> Vec<ShaderFile> {
        let read = || Ok(self.read_shaders());
        self.lists().and_then(|s| once(&s.shaders, read).ok()).unwrap_or_else(|| self.read_shaders())
    }
}

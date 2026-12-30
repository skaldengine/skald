use super::Assets;
use anyhow::Result;
use skald_render::{MaterialDesc, ShaderFile};
use std::sync::{Arc, Mutex, PoisonError};

type Slot<T> = Mutex<Option<Arc<T>>>;

#[derive(Default)]
pub(crate) struct Steady {
    materials: Slot<Vec<(String, MaterialDesc)>>,
    shaders: Slot<Vec<ShaderFile>>,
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
        a.steady.get_or_insert_with(|| all.clone());
        a
    }
    pub fn materials(&self) -> Result<Vec<(String, MaterialDesc)>> {
        self.steady.as_ref().map_or_else(|| self.read_materials(), |s| once(&s.materials, || self.read_materials()))
    }
    pub fn shaders(&self) -> Vec<ShaderFile> {
        let read = || Ok(self.read_shaders());
        self.steady.as_ref().and_then(|s| once(&s.shaders, read).ok()).unwrap_or_else(|| self.read_shaders())
    }
}

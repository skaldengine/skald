use super::Owned;
use crate::{Instance, res::Resources};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Kept {
    at: Option<(u32, u64)>,
    meshes: Arc<[Owned]>,
}
impl Kept {
    pub fn of(&mut self, res: &Resources) -> Arc<[Owned]> {
        let at = Some((res.looks(), res.moves()));
        if self.at != at {
            let one = |m: &crate::res::GpuMesh| res.owned(m.material_names.iter());
            (self.at, self.meshes) = (at, res.meshes.iter().map(one).collect());
        }
        self.meshes.clone()
    }
}
pub(super) fn asks(i: &Instance) -> bool {
    i.paint.is_some() || i.shade.is_some()
}
pub(super) fn of(meshes: &[Owned], i: &Instance) -> Owned {
    meshes.get(i.mesh as usize).copied().unwrap_or_default()
}

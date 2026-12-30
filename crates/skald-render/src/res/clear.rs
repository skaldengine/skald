use super::{MaterialDesc, Once, Resources, any, glass, painted};
use crate::gpu_types::GlassGpu;
use anyhow::{Result, ensure};
use bytemuck::Zeroable;

impl Resources {
    pub(crate) fn is_clear(&self, i: &crate::Instance) -> bool {
        let m = &self.meshes[i.mesh as usize];
        i.paint
            .as_ref()
            .map_or(m.clear.kinds, |p| self.clear(m.material_names.iter().map(|n| p.get(n).unwrap_or(n))).kinds)
            != 0
    }
    pub(crate) fn any_clear(&self, v: &crate::View) -> bool {
        let mut asked = Once::default();
        let meshes = &self.meshes[..];
        any(&v.instances, |i| i.paint.is_none() && meshes[i.mesh as usize].clear.kinds != 0)
            || painted(&v.instances)
                .iter()
                .any(|i| i.paint.as_ref().is_some_and(|p| asked.is_new(i.mesh, p)) && self.is_clear(i))
            || v.fields.iter().any(|f| self.is_clear_field(f))
            || v.growth.as_ref().is_some_and(|g| g.is_clear(self))
    }
    pub(crate) fn is_clear_field(&self, f: &crate::fields::Field) -> bool {
        let known = f.looks.models.iter().filter_map(|m| self.mesh_ids.get(m));
        known.into_iter().any(|i| self.meshes[*i as usize].clear.kinds != 0)
    }
    pub(super) fn clear_again(&mut self) -> Result<()> {
        for i in 0..self.meshes.len() {
            let new = self.clear(self.meshes[i].material_names.iter());
            let old = std::mem::replace(&mut self.meshes[i].clear, new);
            if old != new {
                self.moves += 1;
            }
            if (old.kinds == 0) != (new.kinds == 0) {
                self.rebuild_rays(i)?;
            }
        }
        Ok(())
    }
    pub(crate) fn clear<'a>(&self, names: impl Iterator<Item = &'a String>) -> Clear {
        let kind = |n| self.material_ids.get(n).map_or(0, |i| self.materials[*i as usize].glass.kind);
        Clear::of(names.map(kind))
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Clear {
    pub kinds: u32,
    pub mixed: bool,
}
impl Clear {
    pub(super) fn of(kinds: impl Iterator<Item = u32>) -> Self {
        let (mut all, mut mixed) = (0, false);
        for k in kinds {
            all |= k;
            mixed |= k == 0;
        }
        Self { kinds: all, mixed: mixed && all != 0 }
    }
    pub fn pure(self) -> bool {
        self.kinds != 0 && !self.mixed
    }
}
pub(super) fn clear(name: &str, d: &MaterialDesc) -> Result<GlassGpu> {
    ensure!(
        d.glass.is_none() || d.veil.is_none(),
        "Material '{name}': it has both glass and veil, only one of them is possible"
    );
    if let Some(g) = &d.glass {
        return glass::glass(name, g, !d.bare());
    }
    d.veil.as_ref().map_or(Ok(GlassGpu::zeroed()), |v| glass::veil(name, v, !d.bare()))
}

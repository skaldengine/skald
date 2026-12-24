//! Bilder, die nie zugleich gebraucht werden, teilen sich denselben Speicher.
use super::{Gpu, Image, ImageDesc};
use anyhow::{Context, Result};
use ash::vk;
use gpu_allocator::{
    MemoryLocation,
    vulkan::{Allocation, AllocationCreateDesc, AllocationScheme},
};
use std::sync::Arc;

/// Speicher eines Bildes: seiner allein, oder er gehört mehreren
pub(crate) enum Held {
    Own(Allocation),
    Shared(Arc<Allocation>),
}
impl Held {
    /// Zum Freigeben, sobald das letzte Bild darin gegangen ist
    pub fn last(self) -> Option<Allocation> {
        match self {
            Self::Own(a) => Some(a),
            Self::Shared(a) => Arc::into_inner(a),
        }
    }
}

/// Jede Gruppe beginnt vorn, ihre Bilder liegen hintereinander. Rückgabe: was der ganze Speicher können muss, und wo
/// jedes Bild darin beginnt. `None`: Es gibt keinen Speicher, der alle aufnehmen könnte
fn lay(groups: &[Vec<vk::MemoryRequirements>]) -> Option<(vk::MemoryRequirements, Vec<Vec<u64>>)> {
    let mut all = vk::MemoryRequirements { size: 0, alignment: 1, memory_type_bits: !0 };
    let mut places = vec![];
    for g in groups {
        let mut at = 0u64;
        let mut row = vec![];
        for r in g {
            at = at.next_multiple_of(r.alignment);
            row.push(at);
            at += r.size;
            all.alignment = all.alignment.max(r.alignment);
            all.memory_type_bits &= r.memory_type_bits;
        }
        all.size = all.size.max(at);
        places.push(row);
    }
    (all.memory_type_bits != 0 && all.size > 0).then_some((all, places))
}

impl Gpu {
    /// Gruppen von Bildern im selben Speicher. Innerhalb eines Bildes auf dem Schirm darf immer nur eine Gruppe dran
    /// sein, und ihr Inhalt überlebt es nicht. Vor der ersten Benutzung ruft jede [`crate::Cmd::anew`] auf
    pub fn images_in_turn(&self, name: &str, groups: &[Vec<ImageDesc>]) -> Result<Vec<Vec<Image>>> {
        let mut bare: Vec<Vec<vk::Image>> = vec![];
        let drop_all = |all: &[Vec<vk::Image>]| {
            all.iter().flatten().for_each(|i| unsafe { self.dev.destroy_image(*i, None) });
        };
        for g in groups {
            bare.push(vec![]);
            for d in g {
                match self.bare_image(d) {
                    Ok(i) => bare.last_mut().unwrap().push(i),
                    Err(e) => {
                        drop_all(&bare);
                        return Err(e);
                    }
                }
            }
        }
        let needs = |i: &vk::Image| unsafe { self.dev.get_image_memory_requirements(*i) };
        let needs: Vec<Vec<_>> = bare.iter().map(|g| g.iter().map(needs).collect()).collect();
        let Some((all, places)) = lay(&needs) else {
            // Diese Karte hält sie getrennt, dann bekommt jedes seinen eigenen
            drop_all(&bare);
            return groups.iter().map(|g| g.iter().map(|d| self.image(d)).collect::<Result<Vec<_>>>()).collect();
        };
        let shared = self
            .allocate(&AllocationCreateDesc {
                name,
                requirements: all,
                location: MemoryLocation::GpuOnly,
                linear: false,
                allocation_scheme: AllocationScheme::GpuAllocatorManaged,
            })
            .inspect_err(|_| drop_all(&bare))
            .with_context(|| format!("Images '{name}' with {} MB do not fit into memory", all.size >> 20))?;
        let shared = Arc::new(shared);
        let one = |d: &ImageDesc, raw: vk::Image, at: u64| {
            unsafe { self.dev.bind_image_memory(raw, shared.memory(), shared.offset() + at)? };
            self.dressed(d, raw, Held::Shared(shared.clone()))
        };
        let mut out = vec![];
        for ((g, raws), row) in groups.iter().zip(&bare).zip(&places) {
            let each = g.iter().zip(raws).zip(row);
            out.push(each.map(|((d, i), at)| one(d, *i, *at)).collect::<Result<Vec<_>>>()?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn need(size: u64, alignment: u64, memory_type_bits: u32) -> vk::MemoryRequirements {
        vk::MemoryRequirements { size, alignment, memory_type_bits }
    }
    #[test]
    fn groups_lie_on_top_of_each_other_and_images_behind_each_other() {
        let first = vec![need(100, 64, 0b111), need(50, 64, 0b110)];
        let second = vec![need(300, 256, 0b011)];
        let (all, places) = lay(&[first, second, vec![]]).unwrap();
        assert_eq!((all.size, all.alignment, all.memory_type_bits), (300, 256, 0b010));
        assert_eq!(places, [vec![0, 128], vec![0], vec![]]);
    }
    #[test]
    fn images_that_cannot_share_do_not() {
        assert!(lay(&[vec![need(8, 1, 0b01)], vec![need(8, 1, 0b10)]]).is_none());
        assert!(lay(&[vec![]]).is_none());
    }
}

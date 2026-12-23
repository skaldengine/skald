//! Welcher Durchgang rechnet die Materialien? Lack, `fabric` und weitere Lagen kennt nur der größere, siehe
//! `shaders/geometry_resolve.slang`. Allein dass ihr Code dasteht, kostet Zeit. Deshalb läuft er nur, solange etwas in
//! der Szene ihn braucht, nicht schon, weil es irgendwo im Spiel ein Auto gibt.
use super::{Resources, flags};
use crate::{Instance, fields::Field, gpu_types::MaterialGpu};
use std::{collections::HashSet, sync::Arc};

/// Welche Netze solche Materialien tragen
#[derive(Default)]
pub(super) struct Rich {
    /// Stand der Materialien und Netze, für den es gilt
    at: Option<(u32, u64)>,
    meshes: Vec<bool>,
}
/// Glas zeichnet ein eigener Durchgang
pub(super) fn needs(m: &MaterialGpu) -> bool {
    m.flags & flags::GLASS == 0 && (m.stack_n > 0 || m.flags & (flags::PAINT | flags::PLAIN | flags::FABRIC) != 0)
}
impl Resources {
    pub(crate) fn is_rich(&mut self, things: &[Instance], fields: &[Arc<Field>]) -> bool {
        if !self.rich {
            return false;
        }
        let at = Some((self.looks, self.moves));
        if self.wearers.at != at {
            let meshes = self.meshes.iter().map(|m| m.material_names.iter().any(|n| self.wants(n))).collect();
            self.wearers = Rich { at, meshes };
        }
        let mesh = |i: u32| self.wearers.meshes.get(i as usize).is_some_and(|r| *r);
        if fields.iter().flat_map(|f| &f.looks.models).filter_map(|m| self.mesh_ids.get(m)).any(|i| mesh(*i)) {
            return true;
        }
        // Umgefärbtes trägt andere Materialien als sein Netz, Gleiches wird nur einmal gefragt
        let mut asked = HashSet::new();
        things.iter().any(|i| match &i.paint {
            None => mesh(i.mesh),
            Some(p) => {
                asked.insert((i.mesh, Arc::as_ptr(p) as usize))
                    && self.meshes[i.mesh as usize]
                        .material_names
                        .iter()
                        .any(|n| self.wants(p.get(n).filter(|m| self.material_ids.contains_key(*m)).unwrap_or(n)))
            }
        })
    }
    fn wants(&self, name: &str) -> bool {
        self.material_ids.get(name).is_some_and(|i| needs(&self.materials[*i as usize]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    #[test]
    fn smooth_glass_does_not_need_the_larger_pass() {
        let of = |flags, stack_n| needs(&MaterialGpu { flags, stack_n, ..MaterialGpu::zeroed() });
        assert!(!of(0, 0) && !of(flags::GLASS | flags::PLAIN, 0));
        assert!(of(flags::PAINT, 0) && of(flags::FABRIC, 0) && of(0, 1));
    }
}

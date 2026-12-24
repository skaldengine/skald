//! Welcher Durchgang rechnet die Materialien? Lack, `fabric`, `groom`, `skin` und weitere Lagen kennt nur der größere,
//! siehe `shaders/geometry_resolve.slang`. Allein dass ihr Code dasteht, kostet Zeit. Deshalb läuft er nur, solange etwas in
//! der Szene ihn braucht, nicht schon, weil es irgendwo im Spiel ein Auto gibt, und dann nur für dessen Bildpunkte.
use super::{Once, Resources, flags, looks, own::OWN};
use crate::{
    Instance, View,
    gpu_types::{LayerGpu, MaterialGpu},
};
use std::{collections::BTreeMap, sync::Arc};

/// Welche Netze solche Materialien tragen
#[derive(Default)]
pub(super) struct Rich {
    /// Stand der Materialien und Netze, für den es gilt
    at: Option<(u32, u64)>,
    meshes: Vec<bool>,
}
const LARGE: u32 = flags::PAINT | flags::FABRIC | flags::GROOM;
/// Glas zeichnet ein eigener Durchgang, und was ein Shader des Spiels ausrechnet, ebenso
pub(super) fn needs(m: &MaterialGpu) -> bool {
    m.flags & (flags::GLASS | OWN) == 0 && (m.flags & flags::PLAIN != 0 || large(m))
}
/// Auch der Durchgang mit den Shadern des Spiels hat eine kleine Fassung. Ohne Lagen kommt sie aus
pub(super) fn needs_own(m: &MaterialGpu) -> bool {
    m.flags & (flags::GLASS | OWN) == OWN && large(m)
}
fn large(m: &MaterialGpu) -> bool {
    m.stack_n > 0 || m.flags & LARGE != 0 || deep(m) || pored(m)
}
/// Dasselbe für den Shader
pub(super) fn mark(m: &mut MaterialGpu) {
    m.flags = m.flags & !flags::RICH | if needs(m) { flags::RICH } else { 0 };
}
/// Tiefe in einer Textur, die ohne UV auf dem Modell liegt. Auf Gelände und mit UV kann sie auch der kleine Durchgang
fn deep(m: &MaterialGpu) -> bool {
    let on = |l: &LayerGpu, uv: u32| l.pom > 0.0 && m.flags & uv == 0;
    m.flags & flags::TERRAIN == 0 && (on(&m.a, flags::UV_A) || m.flags & flags::SECOND != 0 && on(&m.b, flags::UV_B))
}
/// Haut mit `skin`
fn pored(m: &MaterialGpu) -> bool {
    m.flags & flags::SKIN != 0 && m.glass.ragged > 0.0
}
impl Resources {
    pub(crate) fn is_rich(&mut self, things: &[Instance], v: &View) -> bool {
        if !self.rich {
            return false;
        }
        let at = Some((self.looks, self.moves));
        if self.wearers.at != at {
            let meshes = self.meshes.iter().map(|m| m.material_names.iter().any(|n| self.wants(n))).collect();
            self.wearers = Rich { at, meshes };
        }
        let mesh = |i: u32| self.wearers.meshes.get(i as usize).is_some_and(|r| *r);
        let fields = v.fields.iter().flat_map(|f| &f.looks.models);
        let plants = v.growth.iter().flat_map(|g| g.sorts.iter().map(|s| &s.model));
        if fields.chain(plants).filter_map(|m| self.mesh_ids.get(m)).any(|i| mesh(*i)) {
            return true;
        }
        // Umgefärbtes trägt andere Materialien als sein Netz, Gleiches wird nur einmal gefragt
        let mut asked = Once::default();
        let mut one = |i: u32, paint: &Option<Arc<BTreeMap<String, String>>>| match paint {
            None => mesh(i),
            Some(p) => {
                asked.is_new(i, p)
                    && self.meshes[i as usize]
                        .material_names
                        .iter()
                        .any(|n| self.wants(p.get(n).filter(|m| self.material_ids.contains_key(*m)).unwrap_or(n)))
            }
        };
        let far = v.crowd.as_ref().filter(|c| !c.is_empty()).map_or(&[][..], |c| c.dresses());
        far.iter().any(|d| self.mesh_ids.get(&d.model).is_some_and(|i| one(*i, &d.paint)))
            || looks(things).iter().any(|i| one(i.mesh, &i.paint))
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
        assert!(!of(OWN | flags::PAINT, 0));
        let own = |flags| needs_own(&MaterialGpu { flags, ..MaterialGpu::zeroed() });
        assert!(own(OWN | flags::PAINT) && !own(OWN | flags::PLAIN) && !own(flags::PAINT));
        assert!(of(flags::PAINT, 0) && of(flags::FABRIC, 0) && of(flags::GROOM, 0) && of(0, 1));
    }
    #[test]
    fn the_shader_learns_which_pixels_are_whose() {
        let mut m = MaterialGpu { flags: flags::FABRIC, ..MaterialGpu::zeroed() };
        mark(&mut m);
        assert_eq!(m.flags, flags::FABRIC | flags::RICH);
        m.flags = flags::RICH;
        mark(&mut m);
        assert_eq!(m.flags, 0);
    }
    #[test]
    fn only_skin_with_pores_needs_it() {
        let mut m = MaterialGpu { flags: flags::SKIN, ..MaterialGpu::zeroed() };
        assert!(!needs(&m));
        m.glass.ragged = 1.0;
        assert!(needs(&m));
    }
    #[test]
    fn depth_needs_it_only_without_uvs_and_off_the_terrain() {
        let of = |flags| {
            let a = LayerGpu { pom: 0.03, ..LayerGpu::zeroed() };
            needs(&MaterialGpu { flags, a, ..MaterialGpu::zeroed() })
        };
        assert!(of(0) && !of(flags::UV_A) && !of(flags::TERRAIN));
    }
}

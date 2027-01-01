use super::{Once, Resources, any, flags, own::OWN, painted};
use crate::{
    Instance, View,
    gpu_types::{LayerGpu, MaterialGpu},
};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Default)]
pub(super) struct Rich {
    at: Option<(u32, u64)>,
    meshes: Vec<[bool; 3]>,
}
const LARGE: u32 = flags::PAINT | flags::FABRIC | flags::GROOM;
pub(crate) fn needs(m: &MaterialGpu) -> bool {
    m.flags & (flags::GLASS | OWN) == 0 && (m.flags & flags::PLAIN != 0 || large(m))
}
pub(super) fn needs_own(m: &MaterialGpu) -> bool {
    m.flags & (flags::GLASS | OWN) == OWN && large(m)
}
pub(crate) fn is_bare(m: &MaterialGpu) -> bool {
    m.flags & flags::BARE != 0
}
#[derive(Clone, Copy, Default)]
pub(super) struct Reads {
    pub road: bool,
    pub pictures: bool,
}
fn wants_least(m: &MaterialGpu, reads: Reads) -> bool {
    if reads.pictures && m.flags & OWN != 0 {
        return true;
    }
    let road = if reads.road { 0 } else { flags::ROAD };
    let kinds = 32 | 64 | 256 | 512 | 2048 | flags::TERRAIN | road | flags::FLESH | flags::EYE | flags::HAIR;
    let more = kinds | flags::GLASS | flags::SECOND | flags::FUR | flags::CUTOUT;
    m.flags & (more | OWN | flags::PLAIN) == OWN | flags::PLAIN
        && [m.wear, m.folds, m.moss, m.pane, m.relief].iter().all(|k| *k <= 0.0)
}
fn large(m: &MaterialGpu) -> bool {
    m.stack_n > 0 || m.flags & LARGE != 0 || deep(m) || pored(m)
}
pub(super) fn mark(m: &mut MaterialGpu, reads: Reads) {
    m.flags &= !(flags::RICH | flags::BARE);
    m.flags |= if needs(m) || needs_own(m) { flags::RICH } else { 0 };
    m.flags |= if wants_least(m, reads) { flags::BARE } else { 0 };
    let bare = MaterialGpu { stack_n: 0, ..*m };
    m.ends = if needs(&bare) || needs_own(&bare) { 0.0 } else { m.ends };
}
fn is_fine(m: &MaterialGpu) -> bool {
    let road = flags::ROAD | flags::SECOND;
    m.flags & (flags::GLASS | OWN) == 0 && (m.ends > 0.0 || m.flags & road == road && m.paint.coat > 0.0)
}
pub(super) fn sees_far(m: &MaterialGpu) -> bool {
    m.flags & (flags::GLASS | flags::GROOM) == 0 && m.glass.thick > 0.0
}
fn deep(m: &MaterialGpu) -> bool {
    let on = |l: &LayerGpu, uv: u32| l.pom > 0.0 && m.flags & uv == 0;
    m.flags & flags::TERRAIN == 0 && (on(&m.a, flags::UV_A) || m.flags & flags::SECOND != 0 && on(&m.b, flags::UV_B))
}
fn pored(m: &MaterialGpu) -> bool {
    m.flags & flags::SKIN != 0 && m.glass.ragged > 0.0
}
impl Resources {
    pub(crate) fn is_rich(&mut self, things: &[Instance], v: &View) -> bool {
        self.rich && self.shows(0, things, v)
    }
    pub(crate) fn is_fine(&mut self, things: &[Instance], v: &View) -> bool {
        self.fine && self.shows(1, things, v)
    }
    pub(crate) fn mirrors_far(&mut self, things: &[Instance], v: &View) -> bool {
        self.mirrors && self.shows(2, things, v)
    }
    fn shows(&mut self, what: usize, things: &[Instance], v: &View) -> bool {
        let at = Some((self.looks, self.moves));
        if self.wearers.at != at {
            let of = |names: &[String]| [0, 1, 2].map(|k| names.iter().any(|n| self.wants(k, n)));
            let meshes = self.meshes.iter().map(|m| of(&m.material_names)).collect();
            self.wearers = Rich { at, meshes };
        }
        let mesh = |i: u32| self.wearers.meshes.get(i as usize).is_some_and(|r| r[what]);
        let fields = v.fields.iter().flat_map(|f| &f.looks.models);
        let plants = v.growth.iter().flat_map(|g| g.sorts.iter().map(|s| &s.model));
        if fields.chain(plants).filter_map(|m| self.mesh_ids.get(m)).any(|i| mesh(*i)) {
            return true;
        }
        let mut asked = Once::default();
        let mut one = |i: u32, paint: &Option<Arc<BTreeMap<String, String>>>| match paint {
            None => mesh(i),
            Some(p) => {
                asked.is_new(i, p)
                    && self.meshes[i as usize]
                        .material_names
                        .iter()
                        .any(|n| self.wants(what, p.get(n).filter(|m| self.material_ids.contains_key(*m)).unwrap_or(n)))
            }
        };
        let far = v.crowd.as_ref().filter(|c| !c.is_empty()).map_or(&[][..], |c| c.dresses());
        far.iter().any(|d| self.mesh_ids.get(&d.model).is_some_and(|i| one(*i, &d.paint)))
            || any(things, |i| i.paint.is_none() && mesh(i.mesh))
            || painted(things).iter().any(|i| one(i.mesh, &i.paint))
    }
    fn wants(&self, what: usize, name: &str) -> bool {
        self.material_ids.get(name).is_some_and(|i| [needs, is_fine, sees_far][what](&self.materials[*i as usize]))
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
        mark(&mut m, Reads::default());
        assert_eq!(m.flags, flags::FABRIC | flags::RICH);
        m.flags = flags::RICH;
        mark(&mut m, Reads::default());
        assert_eq!(m.flags, 0);
        for (all, rich) in [(OWN | flags::PAINT, true), (OWN | flags::PLAIN, false)] {
            m.flags = all;
            mark(&mut m, Reads::default());
            assert_eq!(m.flags & flags::RICH != 0, rich, "{all}");
        }
    }
    #[test]
    fn a_shader_that_paints_everything_itself_needs_the_smallest_program() {
        let plain = MaterialGpu { flags: OWN | flags::PLAIN | flags::UV_A, ..MaterialGpu::zeroed() };
        let of = |m: MaterialGpu| {
            let mut m = m;
            mark(&mut m, Reads::default());
            m.flags & flags::BARE != 0
        };
        assert!(of(plain) && of(MaterialGpu { stack_n: 2, ends: 25.0, sss: 0.3, ..plain }));
        assert!(!of(MaterialGpu { flags: OWN, ..plain }) && !of(MaterialGpu { flags: flags::PLAIN, ..plain }));
        for more in [flags::TERRAIN, flags::SECOND, flags::ROAD, flags::FUR, flags::CUTOUT, flags::SKIN, 256, 2048] {
            assert!(!of(MaterialGpu { flags: plain.flags | more, ..plain }), "{more}");
        }
        let aged = [
            MaterialGpu { wear: 0.6, ..plain },
            MaterialGpu { folds: 0.6, ..plain },
            MaterialGpu { moss: 0.6, ..plain },
            MaterialGpu { pane: 0.6, ..plain },
            MaterialGpu { relief: 0.02, ..plain },
        ];
        assert!(aged.into_iter().all(|m| !of(m)));
    }
    #[test]
    fn a_shader_that_paints_the_surface_keeps_edge_and_relief_in_the_smallest_program() {
        let of = |flags, relief, pictures| {
            let mut m = MaterialGpu { flags, relief, ..MaterialGpu::zeroed() };
            mark(&mut m, Reads { road: false, pictures });
            m.flags & (flags::BARE | flags::RICH | flags::PLAIN)
        };
        let fern = OWN | flags::UV_A | flags::CUTOUT;
        assert_eq!(
            [of(fern, 0.0, true), of(OWN, 0.03, true)],
            [flags::BARE; 2],
            "this alone tells it from a plain one"
        );
        assert_eq!([of(fern, 0.0, false), of(OWN, 0.03, false), of(flags::CUTOUT, 0.0, true)], [0; 3]);
        assert_eq!(of(fern | flags::PLAIN, 0.0, true), flags::BARE | flags::PLAIN);
    }
    #[test]
    fn a_road_needs_no_more_if_its_shader_draws_the_marks() {
        let of = |more, reads_road| {
            let mut m = MaterialGpu { flags: OWN | flags::PLAIN | flags::ROAD | more, ..MaterialGpu::zeroed() };
            mark(&mut m, Reads { road: reads_road, pictures: false });
            is_bare(&m)
        };
        assert!(of(0, true) && !of(0, false) && !of(flags::SECOND, true));
    }
    #[test]
    fn only_a_material_that_is_plain_without_its_layers_ends_with_them() {
        let of = |flags| {
            let mut m = MaterialGpu { flags, stack_n: 2, ends: 25.0, ..MaterialGpu::zeroed() };
            mark(&mut m, Reads::default());
            (m.flags & flags::RICH != 0, m.ends)
        };
        assert_eq!([of(0), of(OWN), of(OWN | flags::PLAIN)], [(true, 25.0); 3]);
        assert_eq!([of(flags::PAINT), of(OWN | flags::FABRIC), of(flags::PLAIN)], [(true, 0.0); 3]);
    }
    #[test]
    fn only_tar_over_cracks_and_layers_that_end_need_the_finer_step() {
        let of = |flags, coat, ends| {
            let mut m = MaterialGpu { flags, ends, stack_n: (ends > 0.0) as u32, ..MaterialGpu::zeroed() };
            m.paint.coat = coat;
            mark(&mut m, Reads::default());
            is_fine(&m)
        };
        let road = flags::ROAD | flags::SECOND;
        assert!(of(road, 1.0, 0.0) && of(0, 0.0, 25.0));
        assert!(!of(road, 0.0, 0.0) && !of(flags::ROAD, 1.0, 0.0) && !of(flags::PAINT, 1.0, 25.0));
        assert!(!of(road | OWN, 1.0, 0.0) && !of(OWN, 0.0, 25.0), "a shader of the game has steps of its own");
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

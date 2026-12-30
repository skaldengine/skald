use super::{Field, crowd, makes::Makes, store::KindGpu};
use crate::{View, res::Resources};

pub(super) fn has_own(res: &Resources, makes: &Makes, v: &View) -> bool {
    let mut plants = v.growth.iter().flat_map(|g| g.sorts.iter().map(|s| &s.model));
    let mut walkers = v.crowd.iter().flat_map(|c| c.dresses());
    makes.has_own()
        || plants.any(|m| bare(res, m).flags & crate::view::I_OWN != 0)
        || walkers.any(|d| crowd::owned(res, d).any)
}
pub(super) fn widest(kinds: &[KindGpu]) -> f32 {
    kinds.iter().fold(0.0, |m, k| k.reach.max(m))
}
pub(super) fn bare(res: &Resources, model: &str) -> KindGpu {
    let id = res.mesh_ids.get(model).copied();
    let m = id.map(|i| &res.meshes[i as usize]);
    let clear = m.map_or(0, |m| crate::frame::see(m.clear));
    let own = m.map_or_else(Default::default, |m| res.owned(m.material_names.iter()));
    let cut = if m.is_some_and(|m| m.cut) { crate::view::I_CUT } else { 0 };
    let sticks = if m.is_some_and(|m| m.sticks) { crate::view::I_STICKER } else { 0 };
    KindGpu {
        mesh: id.unwrap_or(u32::MAX),
        flags: cut | sticks | clear | crate::own::flags(own),
        lod_bias: 1.0,
        far: 0.0,
        limit: 1.0,
        amount: -1.0,
        reach: own.reach,
        paint: 0,
        sheet: u32::MAX,
    }
}
pub(super) fn snow(f: &Field, v: &View) -> f32 {
    if f.looks.snow < 0.0 { v.snow_cover } else { f.looks.snow }
}

use super::{Field, crowd, store::KindGpu};
use crate::{I_WIND, View, res::Resources};

pub(super) fn has_own(res: &Resources, v: &View) -> bool {
    let fields = v.fields.iter().flat_map(|f| &f.looks.models);
    let plants = v.growth.iter().flat_map(|g| g.sorts.iter().map(|s| &s.model));
    let mut walkers = v.crowd.iter().flat_map(|c| c.dresses());
    fields.chain(plants).any(|m| bare(res, m).flags & crate::view::I_OWN != 0)
        || walkers.any(|d| crowd::owned(res, d).any)
}
pub(super) fn kind(res: &Resources, model: &str, f: &Field, sheet: &dyn Fn(u32) -> u32) -> KindGpu {
    let mut k = bare(res, model);
    k.flags |= if f.looks.wind { I_WIND } else { 0 };
    k.lod_bias = lod_bias(res, Some(k.mesh).filter(|m| *m != u32::MAX), f);
    if f.looks.wind && k.mesh != u32::MAX {
        k.sheet = sheet(k.mesh);
    }
    k
}
pub(super) fn widest(kinds: &[KindGpu]) -> f32 {
    kinds.iter().fold(0.0, |m, k| k.reach.max(m))
}
pub(super) fn bare(res: &Resources, model: &str) -> KindGpu {
    let id = res.mesh_ids.get(model).copied();
    let m = id.map(|i| &res.meshes[i as usize]);
    let clear = m.map_or(0, |m| crate::frame::see(m.clear));
    let own = m.map_or_else(Default::default, |m| res.owned(m.material_names.iter()));
    KindGpu {
        mesh: id.unwrap_or(u32::MAX),
        flags: if m.is_some_and(|m| m.cut) { crate::view::I_CUT } else { 0 } | clear | crate::own::flags(own),
        lod_bias: 1.0,
        far: 0.0,
        limit: 1.0,
        amount: -1.0,
        reach: own.reach,
        paint: 0,
        sheet: u32::MAX,
    }
}
fn lod_bias(res: &Resources, id: Option<u32>, f: &Field) -> f32 {
    if f.looks.wind && id.is_some_and(|i| res.meshes[i as usize].info.cards) { 0.45 } else { 1.0 }
}
pub(super) fn snow(f: &Field, v: &View) -> f32 {
    if f.looks.snow < 0.0 { v.snow_cover } else { f.looks.snow }
}

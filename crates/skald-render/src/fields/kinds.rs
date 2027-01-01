use super::{Field, crowd, makes::Makes, store::KindGpu};
use crate::{
    View,
    own::{Owned, Seen},
    res::Resources,
};

pub(super) fn shown(res: &Resources, makes: &Makes, v: &View) -> Seen {
    let plants = v.growth.iter().flat_map(|g| g.sorts.iter().map(|s| owned(res, &s.model)));
    let walkers = v.crowd.iter().flat_map(|c| c.dresses()).map(|d| crowd::owned(res, d));
    let all = plants.chain(walkers).chain(makes.owned());
    let seen = all.fold(Seen::default(), |all, o| all.and(Seen::of(&o, res.own_whole)));
    Seen { bare: false, ..seen }
}
fn owned(res: &Resources, model: &str) -> Owned {
    let m = res.mesh_ids.get(model).map(|i| &res.meshes[*i as usize]);
    m.map_or_else(Default::default, |m| res.owned(m.material_names.iter()))
}
pub(super) fn widest(kinds: &[KindGpu]) -> f32 {
    kinds.iter().fold(0.0, |m, k| k.reach.max(m))
}
pub(super) fn bare(res: &Resources, model: &str) -> KindGpu {
    let id = res.mesh_ids.get(model).copied();
    let m = id.map(|i| &res.meshes[i as usize]);
    let clear = m.map_or(0, |m| crate::frame::see(m.clear));
    let own = owned(res, model);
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

use super::{
    super::{T_FAR, eye::Eye},
    wish::{suits, turns},
};
use crate::{Renderer, View, res::GpuMesh};
use std::iter::once;

#[derive(Clone, Debug, PartialEq)]
pub struct Unpictured {
    pub model: String,
    pub looks: Vec<(String, String)>,
}
impl Renderer {
    pub fn unpictured(&self, v: &View) -> Vec<Unpictured> {
        let (Some(t), Some(p)) = (self.t.as_ref(), self.passes.there()) else { return vec![] };
        if self.tests & T_FAR != 0 {
            return vec![];
        }
        let (res, light) = (&self.res, p.rays.is_none());
        let eye = Eye::new(&v.cam, t, 1.0, 0, 8);
        let refused = |m: &GpuMesh| suits(m, light) && !turns(res, m, light);
        let mut all: Vec<_> = self.portraits.around(res, v, (&eye, light), &refused).into_iter().collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let named = |(i, _): (u32, f32)| {
            let model = res.mesh_ids.iter().filter(|m| *m.1 == i).map(|m| m.0).min()?.clone();
            let own = res.meshes[i as usize].material_names.iter().filter(|n| res.owned(once(*n)).any);
            let shader = |n: &String| res.named(*res.material_ids.get(n)?).1.shader.clone();
            let mut looks: Vec<_> = own.filter_map(|n| Some((n.clone(), shader(n)?))).collect();
            looks.sort();
            looks.dedup();
            Some(Unpictured { model, looks })
        };
        all.into_iter().filter_map(named).collect()
    }
}

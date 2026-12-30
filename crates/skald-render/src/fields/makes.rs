use super::{
    Field,
    kinds::{bare, widest},
    store::KindGpu,
};
use crate::{
    I_WIND, View,
    own::{self, Owned},
    res::{GpuMesh, Resources},
    view::I_OWN,
};
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

pub(crate) struct Known {
    pub meshes: Vec<Option<u32>>,
    pub own: Vec<Owned>,
    pub sign: u64,
    pub clear: bool,
}
impl Known {
    pub fn of<'a>(models: impl Iterator<Item = &'a String>, res: &Resources) -> Self {
        let meshes: Vec<Option<u32>> = models.map(|m| res.mesh_ids.get(m).copied()).collect();
        let of =
            |i: &Option<u32>| i.map(|i| res.owned(res.meshes[i as usize].material_names.iter())).unwrap_or_default();
        let own: Vec<Owned> = meshes.iter().map(of).collect();
        let mut h = DefaultHasher::new();
        own.iter().for_each(|o| own::flags(*o).hash(&mut h));
        for i in &meshes {
            let about = |m: &GpuMesh| (m.key, m.clear.kinds, m.clear.mixed, m.gpu.materials);
            i.map(|i| (i, about(&res.meshes[i as usize]))).hash(&mut h);
        }
        let clear = meshes.iter().flatten().any(|i| res.meshes[*i as usize].clear.kinds != 0);
        Self { meshes, own, sign: h.finish(), clear }
    }
}

pub(crate) struct Make {
    pub known: Known,
    kinds: Vec<KindGpu>,
    wind: bool,
}
impl Make {
    fn new(f: &Field, res: &Resources) -> Self {
        let wind = f.looks.wind;
        let kind = |m: &String| {
            let k = bare(res, m);
            let cards = wind && res.meshes.get(k.mesh as usize).is_some_and(|m| m.info.cards);
            let flags = k.flags | if wind { I_WIND } else { 0 };
            KindGpu { flags, lod_bias: if cards { 0.45 } else { 1.0 }, ..k }
        };
        Self { known: Known::of(f.looks.models.iter(), res), kinds: f.looks.models.iter().map(kind).collect(), wind }
    }
    pub fn kinds(&self, sheet: &dyn Fn(u32) -> u32) -> Vec<KindGpu> {
        let shown = |k: &KindGpu| KindGpu { sheet: sheet(k.mesh), ..*k };
        self.kinds.iter().map(|k| if self.wind && k.mesh != u32::MAX { shown(k) } else { *k }).collect()
    }
    pub fn reach(&self) -> f32 {
        widest(&self.kinds)
    }
}

#[derive(Default)]
pub(crate) struct Makes {
    at: Option<(u32, u64)>,
    fields: Vec<(u64, u32)>,
    pub all: Vec<Make>,
}
impl Makes {
    pub fn follow(&mut self, res: &Resources, fields: &[Arc<Field>]) -> bool {
        let at = Some((res.looks(), res.moves()));
        let same = self.fields.len() == fields.len() && self.fields.iter().zip(fields).all(|(k, f)| k.0 == f.key);
        if same && self.at == at {
            return false;
        }
        let mut known: HashMap<(&[String], bool), u32> = HashMap::new();
        let (mut all, mut list) = (vec![], Vec::with_capacity(fields.len()));
        for f in fields {
            let make = *known.entry((&f.looks.models[..], f.looks.wind)).or_insert_with(|| {
                all.push(Make::new(f, res));
                all.len() as u32 - 1
            });
            list.push((f.key, make));
        }
        let signs = |all: &[Make]| all.iter().map(|m| m.known.sign).collect::<Vec<_>>();
        let news = !same || signs(&all) != signs(&self.all);
        (self.at, self.fields, self.all) = (at, list, all);
        news
    }
    pub fn each<'a>(&'a self, v: &'a View) -> impl Iterator<Item = (&'a Field, u32)> {
        v.fields.iter().zip(&self.fields).map(|(f, k)| (&**f, k.1))
    }
    pub fn known(&self, make: u32) -> &Known {
        &self.all[make as usize].known
    }
    pub fn has_own(&self) -> bool {
        self.all.iter().flat_map(|m| &m.kinds).any(|k| k.flags & I_OWN != 0)
    }
}

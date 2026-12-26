use super::{
    Passes,
    raster::{self, Kinds},
};
use crate::{MaterialDesc, Quality, Renderer, View};
use anyhow::Result;
use skald_gpu::Pipe;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rare {
    pub decals: bool,
    pub contact: bool,
    pub rich: bool,
    pub own_rich: bool,
    pub clear: bool,
    pub water: bool,
}
impl Rare {
    pub fn of(mats: &[(String, MaterialDesc)]) -> Self {
        let any = |f: fn(&MaterialDesc) -> bool| mats.iter().any(|m| f(&m.1));
        Self {
            decals: any(|d| d.decal.is_some()),
            rich: any(MaterialDesc::may_be_rich),
            own_rich: any(MaterialDesc::may_be_own_rich),
            clear: any(|d| d.glass.is_some() || d.veil.is_some()),
            ..Self::default()
        }
    }
}
impl Passes {
    pub(crate) fn rare(&self, r: Rare) -> impl Iterator<Item = Pipe> + use<> {
        let marked = r.decals || r.contact;
        let mut all: Vec<Pipe> = vec![];
        let Some(p) = &self.rays else { return all.into_iter() };
        all.extend(p.geometry.rare(marked, r.rich));
        all.extend(p.lighting.rare().filter(|_| r.decals || r.clear));
        all.extend(self.glass.rare().into_iter().filter(|_| r.clear));
        all.extend(self.water.rare().filter(|_| r.water));
        all.into_iter()
    }
}
impl Renderer {
    pub(super) fn want(&mut self, v: &View) -> Result<()> {
        let res = &self.res;
        if v.land.is_some() || res.own.grounds() {
            let (stuck, own) = (res.has_decals() || v.plan.is_some(), res.own.grounds() || res.own.stickers());
            if let Some(r) = &mut self.passes.rays {
                r.geometry.want_land(&mut self.pipelines, stuck, own)?;
            }
        }
        self.passes.want_own(&mut self.pipelines, v, res)?;
        if let Some(r) = &self.passes.raster {
            return self.pipelines.wake(r.wanted(Kinds::of(v, res.rich), raster::air_of(v)));
        }
        let need = Rare {
            decals: res.has_decals() || !v.decals.is_empty() || v.instances.iter().any(|i| i.decals.is_some()),
            contact: v.env.contact.is_some(),
            rich: res.rich,
            own_rich: res.own_rich,
            clear: self.t.as_ref().is_some_and(|t| t.glass.is_some()),
            water: self.passes.water.is_wet(),
        };
        let (p, pl) = (&*self.passes, &mut self.pipelines);
        pl.wake(p.rare(need))?;
        let light = p.light(&self.quality, need.decals || need.clear);
        if !self.live {
            return pl.wake(light);
        }
        let low = Quality { shadows: crate::Rays::Half, ..Quality::default() };
        pl.beside(light.chain(p.light(&low, need.decals || need.clear)));
        pl.tend();
        Ok(())
    }
}

#[test]
fn materials_tell_what_a_game_can_show() {
    let of = |t: &str| Rare::of(&[("m".into(), serde_json::from_str(t).unwrap())]);
    assert_eq!(of(r#"{"a": {"set": "wall"}}"#), Rare::default());
    assert!(of(r#"{"a": {"set": "wall"}, "glass": {}}"#).clear);
    assert!(of(r#"{"a": {"set": "wall"}, "fabric": {}}"#).rich);
    assert!(of(r#"{"a": {"set": "wall", "depth": 0.03}}"#).rich);
    assert!(!of(r#"{"a": {"set": "wall", "depth": 0.03, "uv": true}}"#).rich);
    assert!(!of(r#"{"a": {"set": "wall"}, "fabric": {}, "shader": "x"}"#).rich);
    assert!(of(r#"{"a": {"set": "wall"}, "fabric": {}, "shader": "x"}"#).own_rich);
    assert!(!of(r#"{"a": {"set": ""}, "shader": "x"}"#).own_rich);
    assert!(of(r#"{"a": {"set": "moss"}, "decal": {}}"#).decals);
}

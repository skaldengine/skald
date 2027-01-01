use super::{
    Passes,
    land_steps::Trodden,
    raster::{self, Kinds},
};
use crate::{AIR_WEATHER, Instance, LOOK_HAZE, MaterialDesc, Quality, Renderer, View, land::snow, own::Worn, res::any};
use anyhow::Result;
use skald_gpu::Pipe;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rare {
    pub decals: bool,
    pub contact: bool,
    pub rich: bool,
    pub own_rich: bool,
    pub fine: bool,
    pub mirror: bool,
    pub clear: bool,
    pub water: bool,
    pub hair: bool,
    pub far: bool,
}
impl Rare {
    pub fn of(mats: &[(String, MaterialDesc)]) -> Self {
        let any = |f: fn(&MaterialDesc) -> bool| mats.iter().any(|m| f(&m.1));
        Self {
            decals: any(|d| d.decal.is_some()),
            rich: any(MaterialDesc::may_be_rich),
            own_rich: any(MaterialDesc::may_be_own_rich),
            fine: any(MaterialDesc::may_be_fine),
            mirror: any(|d| d.mirror_reach > 0.0),
            clear: any(|d| d.glass.is_some() || d.veil.is_some()),
            hair: any(|d| d.groom.is_some()),
            ..Self::default()
        }
    }
    fn since(self, old: Self) -> String {
        let all = |r: Self| [r.decals, r.contact, r.rich, r.own_rich, r.fine, r.mirror, r.clear, r.water];
        let words = [
            "decals",
            "[env.contact]",
            "layered materials",
            "shaders of the game on layered materials",
            "a road or layers that end",
            "a mirror that sees far",
            "glass",
            "water",
        ];
        let new = all(self).into_iter().zip(all(old)).zip(words).filter(|((now, before), _)| *now && !before);
        let new: Vec<_> = new.map(|n| n.1).collect();
        if new.is_empty() { "the quality".into() } else { new.join(", ") }
    }
}
impl Passes {
    pub(crate) fn spare(&self, r: Rare, worn: Option<&Worn>) -> impl Iterator<Item = Pipe> + use<> {
        let low = Quality { shadows: crate::Rays::Half, ..Quality::default() };
        let own = self.rays.as_ref().and_then(|p| p.geometry.own);
        let large = r.own_rich || r.decals || r.contact;
        let own = own.into_iter().flat_map(|o| o.spare(worn, large));
        let ground = self.rays.as_ref().and_then(|p| p.geometry.land_own);
        let own: Vec<Pipe> = own.chain(ground.into_iter().flat_map(|l| l.set.spare(worn, r.decals))).collect();
        let panes = self.glass.small().filter(move |_| r.clear);
        panes.chain(self.light(&low, r.decals || r.clear)).chain(own)
    }
    pub(crate) fn rare(&self, r: Rare) -> impl Iterator<Item = Pipe> + use<> {
        let marked = r.decals || r.contact;
        let mut all: Vec<Pipe> = vec![];
        let Some(p) = &self.rays else { return all.into_iter() };
        all.extend(p.geometry.rare(marked, r.rich, r.fine));
        all.extend(Some(p.far_mirror.pipe()).filter(|_| r.mirror));
        all.extend(p.lighting.rare().filter(|_| r.decals || r.clear));
        all.extend(self.glass.rare().into_iter().filter(|_| r.clear));
        all.extend(self.water.rare().filter(|_| r.water));
        all.extend(p.hair.pipes().filter(|_| r.hair));
        all.into_iter()
    }
}
impl Renderer {
    pub(super) fn want(&mut self, v: &View) -> Result<()> {
        let res = &self.res;
        if v.land.is_some() || res.own.grounds() {
            let a = &v.air.gpu;
            let t = Trodden {
                own: res.own.grounds() || res.own.stickers(),
                stuck: res.has_decals() || v.plan.is_some(),
                nrs: v.land.as_ref().map_or(0, |l| res.trodden(l)),
                snow: snow::lies(a),
                snows: snow::lies(a) || a.on & AIR_WEATHER != 0 && a.snow > 0.0,
                cut: v.cut,
            };
            if let Some(r) = &mut self.passes.rays {
                r.geometry.want_land(&mut self.pipelines, t, self.gentle)?;
            }
        }
        self.passes.want_own(&mut self.pipelines, v, res)?;
        if let Some(r) = &self.passes.raster {
            let (now, air) = (Kinds::of(v, res.rich), raster::air_of(v));
            let soon = Kinds { marked: now.marked || res.has_decals(), ..now };
            let mut all: Vec<Pipe> = r.wanted(now, air).chain(r.wanted(soon, air)).chain(r.veils.wanted(v)).collect();
            if !v.effects.kinds.is_empty() {
                all.extend(self.effects.iter().flat_map(|e| e.pipes()));
                let bent = v.effects.kinds.iter().any(|k| k.look >= LOOK_HAZE);
                all.extend(self.passes.haze.pipes().into_iter().filter(|_| bent));
            }
            all.extend(self.passes.volumes.pipes().into_iter().filter(|_| !res.volumes.is_empty()));
            return self.pipelines.wake(|| "effects, the sky or new materials".into(), all.into_iter());
        }
        let need = Rare {
            decals: res.has_decals() || !v.decals.is_empty() || any(&v.instances, Instance::is_marked),
            contact: v.env.contact.is_some(),
            rich: res.rich,
            own_rich: res.own_rich,
            fine: res.fine,
            mirror: res.mirrors && self.quality.gi,
            clear: self.t.as_ref().is_some_and(|t| t.glass.is_some()),
            water: self.passes.water.is_wet(),
            ..Rare::default()
        };
        let old = std::mem::replace(&mut self.needed, need);
        let (p, pl) = (&*self.passes, &mut self.pipelines);
        pl.wake(|| need.since(old), p.rare(need))?;
        let light = p.light(&self.quality, need.decals || need.clear);
        if !self.live && !self.gentle {
            return pl.wake(|| need.since(old), light);
        }
        pl.beside(light.chain(p.spare(need, self.worn.as_ref())));
        pl.take_finished();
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
    let road =
        |more: &str| of(&format!(r#"{{"a": {{"set": "tar"}}, "b": {{"set": "lane"}}, "special": "road"{more}}}"#));
    assert!(road("").fine && !road(r#", "cracks": 0"#).fine && !road(r#", "shader": "x""#).fine);
    let layer = |far: &str| of(&format!(r#"{{"a": {{"set": "wall"}}, "layers": [{{"a": {{"set": "moss"}}{far}}}]}}"#));
    assert!(layer(r#", "far": 30"#).fine && !layer("").fine && layer("").rich);
    assert!(of(r#"{"a": {"set": "coat"}, "groom": {}}"#).hair);
    let mirror = |far: &str| of(&format!(r#"{{"a": {{"set": "", "rough": 0.02}}{far}}}"#)).mirror;
    assert!(mirror(r#", "mirror_reach": 800"#) && !mirror(""));
}
#[test]
fn a_late_program_names_what_is_new_in_the_picture() {
    let glass = Rare { clear: true, ..Rare::default() };
    let all = Rare { decals: true, contact: true, ..glass };
    assert_eq!(all.since(glass), "decals, [env.contact]");
    assert_eq!(all.since(all), "the quality");
}

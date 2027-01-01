use super::{BurnDesc, DecalDesc, FabricDesc, GlassDesc, GroomDesc, PaintDesc, SkinDesc, StackDesc, VeilDesc};
use crate::own::{Shade, Shelf, laid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    pub set: String,
    pub size: f32,
    pub tint: [f32; 3],
    pub rough: f32,
    pub metal: f32,
    pub bump: f32,
    pub bump_far: f32,
    pub depth: f32,
    pub relief: f32,
    pub uv: bool,
    pub detail: f32,
    pub hex: Option<f32>,
}
impl Default for LayerDesc {
    fn default() -> Self {
        Self {
            set: "rock".into(),
            size: 1.0,
            tint: [1.0; 3],
            rough: 1.0,
            metal: 1.0,
            bump: 1.0,
            depth: 0.0,
            relief: 0.0,
            bump_far: 0.0,
            uv: false,
            detail: 1.0,
            hex: None,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MaterialDesc {
    pub a: LayerDesc,
    pub b: Option<LayerDesc>,
    pub c: Option<LayerDesc>,
    pub blend: f32,
    pub emissive: [f32; 3],
    pub glow_mask: f32,
    pub sss: f32,
    pub sparkle: f32,
    pub pane: f32,
    pub snow: f32,
    pub rain: f32,
    pub cracks: f32,
    pub two_sided: bool,
    pub cutout: bool,
    pub keep_normals: bool,
    pub sticker: bool,
    pub evergreen: bool,
    pub cloth: bool,
    pub fur: bool,
    pub grain: bool,
    pub metres: bool,
    pub wear: Option<f32>,
    pub moss: f32,
    pub layers: Vec<StackDesc>,
    pub vary: f32,
    pub contact: Option<f32>,
    pub mirror_reach: f32,
    pub folds: Option<f32>,
    pub special: String,
    pub glass: Option<GlassDesc>,
    pub veil: Option<VeilDesc>,
    pub decal: Option<DecalDesc>,
    pub paint: Option<PaintDesc>,
    pub shader: Option<String>,
    pub shader_paints: bool,
    pub values: Shade,
    pub reach: f32,
    #[serde(skip)]
    pub ground: bool,
    pub fabric: Option<FabricDesc>,
    pub burns: Option<BurnDesc>,
    pub groom: Option<GroomDesc>,
    pub skin: Option<SkinDesc>,
}
impl Default for MaterialDesc {
    fn default() -> Self {
        Self {
            a: Default::default(),
            b: None,
            c: None,
            blend: 3.0,
            emissive: [0.0; 3],
            glow_mask: 0.0,
            sss: 0.0,
            sparkle: 0.0,
            pane: 0.0,
            snow: 1.0,
            rain: 1.0,
            cracks: 1.0,
            two_sided: false,
            cutout: false,
            keep_normals: false,
            sticker: false,
            evergreen: false,
            cloth: false,
            fur: false,
            grain: false,
            metres: false,
            wear: None,
            moss: 0.0,
            layers: vec![],
            vary: 0.2,
            contact: None,
            mirror_reach: 0.0,
            folds: None,
            special: String::new(),
            glass: None,
            veil: None,
            decal: None,
            paint: None,
            shader: None,
            shader_paints: false,
            values: Default::default(),
            reach: 0.0,
            ground: false,
            fabric: None,
            burns: None,
            groom: None,
            skin: None,
        }
    }
}
impl MaterialDesc {
    pub fn painted(&self) -> Option<PaintDesc> {
        self.paint.clone().or_else(|| (self.special == "paint").then(Default::default))
    }
    pub fn woven(&self) -> bool {
        self.cloth || self.fabric.is_some()
    }
    pub fn bare(&self) -> bool {
        let own = self.glass.is_some() || self.veil.is_some() || self.fabric.is_some() || self.painted().is_some();
        let shaded = self.shader.is_some() && self.decal.is_none();
        (own || shaded) && self.a == LayerDesc::default() || shaded && self.a.set.is_empty()
    }
    pub(crate) fn may_be_rich(&self) -> bool {
        self.shader.is_none() && (self.wants_much() || self.bare() && self.glass.is_none() && self.veil.is_none())
    }
    pub(crate) fn may_be_own_rich(&self) -> bool {
        self.shader.is_some() && self.wants_much()
    }
    pub(crate) fn may_be_fine(&self) -> bool {
        let road = self.special == "road" && self.b.is_some() && self.cracks > 0.0;
        self.shader.is_none() && (road || self.layers.iter().any(|l| l.far > 0.0))
    }
    fn wants_much(&self) -> bool {
        let layers = [Some(&self.a), self.b.as_ref()].into_iter().flatten();
        let deep = self.special != "terrain" && !self.shader_paints && layers.clone().any(|l| l.depth > 0.0 && !l.uv);
        let own = self.fabric.is_some() || self.painted().is_some() || self.groom.is_some() || self.skin.is_some();
        let clear = self.glass.is_some() || self.veil.is_some();
        !clear && (own || deep || !self.layers.is_empty())
    }
    pub fn every_layer(&self) -> impl Iterator<Item = &LayerDesc> {
        let a = Some(&self.a).filter(|_| !self.bare());
        let all = a.into_iter().chain(&self.b).chain(&self.c).chain(self.layers.iter().map(|l| &l.a));
        all.filter(|l| !l.set.is_empty())
    }
    pub(super) fn any_smooth(&self) -> bool {
        let more = self.b.iter().chain(&self.c).chain(self.layers.iter().map(|l| &l.a));
        self.shader.is_some() && self.bare() || std::iter::once(&self.a).chain(more).any(|l| l.set.is_empty())
    }
    pub fn has_names(&self) -> bool {
        laid(&self.values).next().is_some()
    }
    pub fn every_set<'a>(&'a self, shelf: &'a Shelf) -> impl Iterator<Item = &'a String> {
        self.every_layer().map(|l| &l.set).chain(self.own_sets(shelf).into_iter().map(|s| s.0))
    }
    pub fn own_sets<'a>(&'a self, shelf: &'a Shelf) -> Vec<(&'a String, Option<f32>)> {
        self.shader.as_deref().map_or(vec![], |s| shelf.laid(s, &self.values))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relief_fades_with_distance_only_when_asked() {
        let of = |t: &str| serde_json::from_str::<LayerDesc>(t).unwrap();
        assert_eq!(of(r#"{"bump": 2}"#).bump_far, 0.0);
        assert_eq!(of(r#"{"bump_far": 45}"#).bump_far, 45.0);
    }
}

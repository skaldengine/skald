use super::Assets;
use crate::scene::SceneDesc;
use skald_land::desc::LayerKind;
use skald_render::Rare;

impl Assets {
    pub fn rare(&self, scenes: &[String]) -> Rare {
        let mut r = Rare::of(&self.materials().unwrap_or_default());
        for s in scenes {
            let Ok(d) = SceneDesc::load(self, s) else { continue };
            r.contact |= d.env.contact.is_some();
            r.decals |= !d.decal.is_empty();
            r.water |= !d.water.is_empty() || self.is_wet(&d);
        }
        r
    }
    fn is_wet(&self, d: &SceneDesc) -> bool {
        let land = d.land.as_ref().and_then(|n| self.land_desc(n).ok());
        land.is_some_and(|l| {
            l.sea.is_some() || l.layer.iter().any(|l| matches!(l.kind, LayerKind::Lake | LayerKind::River))
        })
    }
}

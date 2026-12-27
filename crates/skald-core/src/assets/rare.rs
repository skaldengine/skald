use super::Assets;
use crate::scene::SceneDesc;
use anyhow::Result;
use skald_land::desc::LayerKind;
use skald_render::Rare;

impl Assets {
    pub fn rare(&self, scenes: &[String]) -> Rare {
        let mut r = Rare::of(&self.materials().unwrap_or_default());
        for s in scenes {
            let Ok(d) = self.whole(s) else { continue };
            r.contact |= d.env.contact.is_some();
            r.decals |= !d.decal.is_empty();
            r.far |= d.land.is_some() || !d.scatter.is_empty();
            r.water |= !d.water.is_empty() || self.is_wet(&d);
        }
        r
    }
    fn whole(&self, scene: &str) -> Result<SceneDesc> {
        SceneDesc::load(self, scene).or_else(|e| {
            log::warn!("Not every shader of the scene '{scene}' can be prepared, because it cannot be read: {e:#}");
            SceneDesc::head(self, scene)
        })
    }
    fn is_wet(&self, d: &SceneDesc) -> bool {
        let land = d.land.as_ref().and_then(|n| self.land_desc(n).ok());
        land.is_some_and(|l| {
            l.sea.is_some() || l.layer.iter().any(|l| matches!(l.kind, LayerKind::Lake | LayerKind::River))
        })
    }
}

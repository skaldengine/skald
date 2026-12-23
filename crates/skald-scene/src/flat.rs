//! 2D-Szenen: `[canvas]` macht eine Szene flach, `[[layer]]` staffelt sie. Die Schlüssel selbst beschreibt `skald-2d`.
use super::SceneDesc;
use anyhow::{Context, Result, bail, ensure};
use skald_2d::{CanvasDesc, JointDesc, LayerDesc, tiles::MapDesc};

/// Was eine Szene zur 2D-Szene macht
#[derive(Clone, Debug)]
pub struct FlatDesc {
    pub canvas: CanvasDesc,
    /// Hinten zuerst, `main` ist immer dabei
    pub layers: Vec<LayerDesc>,
    pub maps: Vec<MapDesc>,
    pub joints: Vec<JointDesc>,
}
impl FlatDesc {
    pub(super) fn new(
        canvas: Option<CanvasDesc>,
        layers: Vec<LayerDesc>,
        maps: Vec<MapDesc>,
        joints: Vec<JointDesc>,
    ) -> Result<Option<Box<Self>>> {
        let Some(canvas) = canvas else {
            let few = layers.is_empty() && maps.is_empty() && joints.is_empty();
            ensure!(few, "[[layer]], [[map]] and [[joint]] only work in a 2D scene, one with a [canvas]");
            return Ok(None);
        };
        canvas.check()?;
        let s = Self { canvas, layers: LayerDesc::complete(layers)?, maps, joints };
        for (i, m) in s.maps.iter().enumerate() {
            let at = || format!("[[map]] no. {} '{}'", i + 1, m.name);
            m.check().and_then(|_| s.layer(&m.layer).map(drop)).with_context(at)?;
        }
        s.joints.iter().try_for_each(|j| j.check())?;
        Ok(Some(Box::new(s)))
    }
    /// Stelle einer Ebene, leer = `main`
    pub fn layer(&self, name: &str) -> Result<usize> {
        let want = if name.is_empty() { "main" } else { name };
        self.layers.iter().position(|l| l.name == want).with_context(|| {
            let all: Vec<_> = self.layers.iter().map(|l| l.name.as_str()).collect();
            format!("there is no layer '{name}', only {}", all.join(", "))
        })
    }
}
impl SceneDesc {
    pub fn is_flat(&self) -> bool {
        self.flat.is_some()
    }
    /// Was in einer 2D-Szene keinen Sinn ergibt, und Bilder in einer 3D-Szene
    pub(super) fn check_flat(&self, name: &str) -> Result<()> {
        let file = format!("scenes/{name}.toml");
        let Some(f) = &self.flat else { return Ok(()) };
        let only_3d = [
            ("[sky]", self.sky.is_some()),
            ("[weather]", self.weather.is_some()),
            ("[[water]]", !self.water.is_empty()),
            ("[[mist]]", !self.mist.is_empty()),
            ("[[zone]]", !self.zone.is_empty()),
            ("[[scatter]]", !self.scatter.is_empty()),
            ("[nav]", self.nav.is_some()),
        ];
        if let Some((key, _)) = only_3d.iter().find(|k| k.1) {
            bail!("{file}: {key} belongs to 3D scenes, this one has a [canvas] and is flat. See: skald docs 2d");
        }
        for e in self.entity.iter().chain(self.place.iter().map(|p| &p.base)) {
            let at = e.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
            ensure!(
                e.model.is_empty() && e.character.is_none() && e.collider.is_none(),
                "{at}: model, character and collider are 3D, use sprite and body in a flat scene"
            );
            if let Some(s) = &e.sprite {
                s.check().and_then(|_| f.layer(&s.layer).map(drop)).with_context(|| at.clone())?;
            }
            if let Some(b) = &e.body {
                b.check().with_context(|| at)?;
            }
        }
        Ok(())
    }
}

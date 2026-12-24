//! 2D-Szenen: `[canvas]` macht eine Szene flach, `[[layer]]` staffelt sie. Die Schlüssel selbst beschreibt `skald-2d`.
use super::SceneDesc;
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use skald_2d::{AirDesc, CanvasDesc, JointDesc, LayerDesc, PoolDesc, tiles::MapDesc};

/// Was auch in den weiteren Dateien einer 2D-Szene stehen darf: eine große Karte füllt gern eine eigene
#[derive(Deserialize, Default)]
#[serde(default)]
pub(super) struct More {
    map: Vec<MapDesc>,
    link: Vec<JointDesc>,
    pool: Vec<PoolDesc>,
    air: Vec<AirDesc>,
}
pub(super) const MORE: [&str; 4] = ["map", "link", "pool", "air"];

/// Was eine Szene zur 2D-Szene macht
#[derive(Clone, Default, Debug)]
pub struct FlatDesc {
    pub canvas: CanvasDesc,
    /// Hinten zuerst, `main` ist immer dabei
    pub layers: Vec<LayerDesc>,
    pub maps: Vec<MapDesc>,
    pub joints: Vec<JointDesc>,
    /// Wasser und Luft
    pub pools: Vec<PoolDesc>,
    pub airs: Vec<AirDesc>,
}
impl FlatDesc {
    /// `all`: was die Datei außer `[canvas]` nennt
    pub(super) fn new(canvas: Option<CanvasDesc>, all: Self) -> Result<Option<Box<Self>>> {
        let Some(canvas) = canvas else {
            let lists = [
                ("layer", all.layers.is_empty()),
                ("map", all.maps.is_empty()),
                ("link", all.joints.is_empty()),
                ("pool", all.pools.is_empty()),
                ("air", all.airs.is_empty()),
            ];
            if let Some((key, _)) = lists.iter().find(|l| !l.1) {
                bail!("[[{key}]] only works in a 2D scene, one with a [canvas]. See: skald docs 2d");
            }
            return Ok(None);
        };
        canvas.check()?;
        let s = Self { canvas, layers: LayerDesc::complete(all.layers)?, ..all };
        s.check()?;
        Ok(Some(Box::new(s)))
    }
    /// Kommt aus einer weiteren Datei dazu
    pub(super) fn add(&mut self, m: More) -> Result<()> {
        self.maps.extend(m.map);
        self.joints.extend(m.link);
        self.pools.extend(m.pool);
        self.airs.extend(m.air);
        self.check()
    }
    fn check(&self) -> Result<()> {
        let s = self;
        for (i, m) in s.maps.iter().enumerate() {
            let at = || format!("[[map]] no. {} '{}'", i + 1, m.name);
            m.check().and_then(|_| s.layer(&m.layer).map(drop)).with_context(at)?;
        }
        s.joints.iter().try_for_each(|j| j.check())?;
        for p in &s.pools {
            p.check().and_then(|_| s.layer(&p.layer).map(drop)).context("[[pool]]")?;
        }
        for a in &s.airs {
            a.check().and_then(|_| s.layer(&a.layer).map(drop)).context("[[air]]")?;
        }
        Ok(())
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
            ("[[indoor]]", !self.indoor.is_empty()),
            ("[[joint]]", !self.joint.is_empty()),
            ("[[rope]]", !self.rope.is_empty()),
            ("[[cloth]]", !self.cloth.is_empty()),
            ("[[vehicle]]", !self.vehicle.is_empty()),
            ("[[volume]]", !self.volume.is_empty()),
            ("[[compute]]", !self.compute.is_empty()),
            ("[[screen]]", !self.screen.is_empty()),
        ];
        if let Some((key, _)) = only_3d.iter().find(|k| k.1) {
            ensure!(*key != "[[joint]]", "{file}: joints of a 2D scene are written as [[link]]. See: skald docs 2d");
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

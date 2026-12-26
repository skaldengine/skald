mod common;
mod rays;

pub use common::Common;
pub use rays::RayPasses;

use super::{
    Counts, effects,
    geometry::Geometry,
    raster::{Raster, Smooth},
    volumes,
};
use crate::{Quality, Resources, View};
use anyhow::Result;
use skald_gpu::{Buffer, Gpu, Pipe, Pipelines};
use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
};

pub struct Passes {
    pub(crate) common: Common,
    pub(crate) rays: Option<RayPasses>,
    pub(crate) raster: Option<Raster>,
}
impl Deref for Passes {
    type Target = Common;
    fn deref(&self) -> &Common {
        &self.common
    }
}
impl DerefMut for Passes {
    fn deref_mut(&mut self) -> &mut Common {
        &mut self.common
    }
}
fn smoke(pl: &mut Pipelines, light: bool) {
    effects::enlist(pl, light);
    effects::haze::Haze::new(pl, light);
    volumes::Volumes::new(pl, light);
}
impl Passes {
    pub fn new(gpu: &Arc<Gpu>, pl: &mut Pipelines, rays: bool) -> Result<Self> {
        if !rays {
            let mut common = pl.resting(rests, |pl| Common::new(gpu, pl, false))?;
            common.upscale.smooth_with(Smooth::new(pl)?);
            return Ok(Self { common, rays: None, raster: Some(Raster::new(gpu, pl)?) });
        }
        let geometry = Geometry::new(gpu, pl)?;
        let common = Common::new(gpu, pl, true)?;
        let rays = Some(RayPasses::new(gpu, pl, geometry)?);
        pl.resting(
            |_| true,
            |pl| {
                smoke(pl, true);
                Raster::steps(pl).and(Smooth::new(pl)).map(drop)
            },
        )?;
        Ok(Self { common, rays, raster: None })
    }
    pub(crate) fn enlist(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<()> {
        pl.resting(
            |_| true,
            |pl| {
                smoke(pl, false);
                let geometry = Geometry::new(gpu, pl)?;
                RayPasses::new(gpu, pl, geometry).map(drop)
            },
        )
    }
    pub(crate) fn answers(&self, n: u64) -> &[[u32; 2]] {
        match (&self.rays, &self.raster) {
            (Some(r), _) => r.geometry.sieve.answers(n),
            (None, Some(r)) => r.lists.answers(n),
            (None, None) => &[],
        }
    }
    pub(crate) fn counts(&self, n: u64) -> Counts {
        match (&self.rays, &self.raster) {
            (Some(r), _) => r.geometry.sieve.counts(n),
            (None, Some(r)) => r.lists.counts(n),
            (None, None) => Counts::default(),
        }
    }
    pub(crate) fn shadow_loads(&self) -> Vec<(String, f32)> {
        self.raster.as_ref().map(|r| r.shadows.loads()).unwrap_or_default()
    }
    pub(crate) fn visible(&self) -> Option<&Buffer> {
        let rays = self.rays.as_ref().map(|r| r.geometry.clusters());
        rays.or_else(|| self.raster.as_ref().map(Raster::visible))
    }
    pub(crate) fn light(&self, q: &Quality, clear: bool) -> impl Iterator<Item = Pipe> + use<> {
        self.rays.as_ref().map(|r| r.lighting.wanted(q, clear)).into_iter().flatten()
    }
    pub(super) fn want_own(&mut self, pl: &mut Pipelines, v: &View, res: &Resources) -> Result<()> {
        if let Some(r) = self.rays.as_mut().filter(|_| res.own.any()) {
            let large = res.own_rich || res.has_decals() || v.env.contact.is_some();
            r.geometry.want_own(pl, large)?;
            r.bend.want(pl)?;
        }
        if let Some(r) = self.rays.as_mut().filter(|_| res.own.stickers()) {
            r.geometry.want_stuck(pl)?;
        }
        if !v.compute.is_empty() && self.rays.is_some() {
            self.compute.want(pl, v)?;
        }
        if !v.screens.is_empty() {
            self.screens.want(pl)?;
            if let Some(r) = &mut self.rays {
                r.composite.want_own(pl, v)?;
            }
        }
        Ok(())
    }
}

const LIGHT: [&str; 17] = [
    "air_ambient.slang",
    "air_tables.slang",
    "cloth.slang",
    "cloud_noise.slang",
    "develop.slang",
    "editor_pass.slang",
    "framegen.slang",
    "hzb.slang",
    "morph.slang",
    "own_screens.slang",
    "post.slang",
    "post_debug.slang",
    "skin.slang",
    "ui.slang",
    "ui_bare.slang",
    "ui_painted.slang",
    "ui_plain.slang",
];
pub(crate) fn rests(file: &str) -> bool {
    !LIGHT.contains(&file) && !file.starts_with("fsr_") && !file.starts_with("raster_")
}

#[test]
fn every_pipeline_is_known_from_the_start() {
    let mut seen = 0;
    for f in skald_files::walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/frame")) {
        let text = std::fs::read_to_string(&f).unwrap();
        for part in text.split("fn ").filter(|p| p.contains(".refresh()?") || p.contains(".refresh().")) {
            seen += 1;
            let late = [".compute(\"", ".compute(file", ".add("].iter().any(|n| part.contains(n));
            assert!(!late || part.contains("own"), "{}: use Pipelines::later in fn {part}", f.display());
        }
    }
    assert!(seen > 2, "nothing was read");
}

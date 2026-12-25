mod common;
mod rays;

pub use common::Common;
pub use rays::RayPasses;

use crate::{Quality, Resources, View};
use anyhow::Result;
use skald_gpu::{Gpu, Pipe, Pipelines};
use std::{
    ops::{Deref, DerefMut},
    sync::Arc,
};

pub struct Passes {
    pub(crate) common: Common,
    pub(crate) rays: Option<RayPasses>,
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
impl Passes {
    pub fn new(gpu: &Arc<Gpu>, pl: &mut Pipelines, rays: bool) -> Result<Self> {
        let common = Common::new(gpu, pl)?;
        Ok(Self { common, rays: if rays { Some(RayPasses::new(gpu, pl)?) } else { None } })
    }
    pub(crate) fn light(&self, q: &Quality, clear: bool) -> impl Iterator<Item = Pipe> + use<> {
        self.rays.as_ref().map(|r| r.lighting.wanted(q, clear)).into_iter().flatten()
    }
    pub(super) fn want_own(&mut self, pl: &mut Pipelines, v: &View, res: &Resources) -> Result<()> {
        if res.own.any() {
            let large = res.own_rich || res.has_decals() || v.env.contact.is_some();
            self.geometry.want_own(pl, large)?;
            if let Some(r) = &mut self.rays {
                r.bend.want(pl)?;
            }
        }
        if res.own.stickers() {
            self.geometry.want_stuck(pl)?;
        }
        if !v.compute.is_empty() {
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

use crate::{frame::*, lamps::Store};
use anyhow::Result;
use skald_gpu::{Gpu, Pipelines};
use std::sync::Arc;

pub struct Common {
    pub(crate) geometry: geometry::Geometry,
    pub(crate) figures: figures::Figures,
    pub(crate) lamps: Store,
    pub(crate) sky: sky::Sky,
    pub(crate) fog: fog::Fog,
    pub(crate) cards: cards::Cards,
    pub(crate) haze: effects::haze::Haze,
    pub(crate) volumes: volumes::Volumes,
    pub(crate) particles: particles::Particles,
    pub(crate) motes: motes::Motes,
    pub(crate) tracks: tracks::Tracks,
    pub(crate) plan: plan::Plans,
    pub(crate) upscale: upscale::Upscale,
    pub(crate) post: post::Post,
    pub(crate) water: water::Water,
    pub(crate) glass: glass::Glass,
    pub(crate) decals: decals::Decals,
    pub(crate) framegen: framegen::FrameGen,
    pub(crate) weather: weather::Weather,
    pub(crate) rubber: rubber::RubberMap,
    pub(crate) ui: ui::Ui,
    #[cfg(feature = "editor")]
    pub(crate) editor: editor::Editor,
    pub(crate) snap: snap::Snap,
    pub(crate) compute: compute::Compute,
    pub(crate) screens: screens::Screens,
}
impl Common {
    pub fn new(gpu: &Arc<Gpu>, pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            geometry: geometry::Geometry::new(gpu, pl)?,
            figures: figures::Figures::new(pl),
            lamps: Store::new(gpu, pl)?,
            sky: sky::Sky::new(gpu, pl)?,
            fog: fog::Fog::new(gpu, pl)?,
            cards: cards::Cards::new(pl),
            haze: effects::haze::Haze::new(pl),
            volumes: volumes::Volumes::new(pl),
            particles: particles::Particles::new(pl),
            motes: motes::Motes::new(pl),
            tracks: tracks::Tracks::new(gpu, pl)?,
            plan: Default::default(),
            upscale: upscale::Upscale::new(pl, gpu),
            post: post::Post::new(gpu, pl)?,
            water: water::Water::new(pl),
            glass: glass::Glass::new(pl),
            decals: decals::Decals::new(gpu)?,
            framegen: framegen::FrameGen::new(pl),
            weather: weather::Weather::new(pl),
            rubber: Default::default(),
            ui: ui::Ui::new(pl),
            #[cfg(feature = "editor")]
            editor: editor::Editor::new(gpu, pl)?,
            snap: Default::default(),
            compute: compute::Compute::new(pl),
            screens: screens::Screens::new(pl),
        })
    }
}

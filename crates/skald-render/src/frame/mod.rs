mod bend;
mod beside;
mod cards;
mod composite;
mod compute;
mod contact;
mod ctx;
mod data;
mod decals;
mod denoise;
mod develop;
mod draw;
#[cfg(feature = "editor")]
mod editor;
mod effects;
mod eye;
mod far_mirror;
mod figures;
mod fires;
mod fit;
pub(crate) mod flat;
mod flow;
mod fog;
mod framegen;
mod geometry;
mod glass;
mod hair;
mod indirect;
mod instances;
mod kept;
mod land_steps;
mod later;
mod levels;
mod lighting;
mod mips;
mod mirror;
mod mist_map;
mod motes;
mod own_set;
mod own_steps;
mod particles;
mod passes;
mod picture;
mod pipes;
mod plan;
mod portraits;
mod post;
mod prepare;
mod pyramid;
mod rare;
mod raster;
mod rays;
mod reference;
mod rubber;
mod screens;
mod shade;
mod sieve;
mod skin;
mod sky;
mod snap;
mod steady;
mod tally;
mod targets;
mod tracks;
mod trial;
pub(crate) mod ui;
mod upscale;
mod volumes;
mod water;
mod weather;
mod world;

pub(crate) use effects::Effects;
pub use eye::{Eye, Last};
pub use fit::Wish;
pub use indirect::RoomGpu;
pub(crate) use instances::{Lists, see};
pub(crate) use land_steps::LandSteps;
pub(crate) use levels::{Levels, Turn};
pub(crate) use mirror::Mirror;
pub(crate) use own_set::part;
pub(crate) use own_steps::OwnSteps;
pub use passes::{Common, Passes, RayPasses};
pub(crate) use pipes::coming;
pub(crate) use portraits::Portraits;
pub use portraits::Unpictured;
pub use rare::Rare;
pub(crate) use rays::{Found, Look, One, Rays, See, mark, rough};
pub use sieve::Counts;
pub use snap::SNAP;
pub(crate) use tally::Numbers;
pub use tally::Share;
pub use targets::{Inner, RayImages, Targets, Want};
pub use trial::*;
pub use upscale::{Libraries, Method};

use crate::{Instance, MAX_INST, Renderer, View};
use anyhow::Result;
use ctx::Ctx;
use geometry::Task;
use prepare::Ready;
use skald_gpu::Cmd;

impl Renderer {
    pub(crate) fn record(&mut self, cmd: &mut Cmd, v: &View) -> Result<()> {
        let ready = self.prepare(cmd, v)?;
        self.draw(cmd, v, &ready)?;
        let Ready { eye, lists, .. } = ready;
        self.lists = lists;
        self.last = Last { vp: eye.vp_clean, inv: eye.vp.inverse(), cam: eye.pos, time: v.time };
        Ok(())
    }
    pub fn shadow_loads(&self) -> Vec<(String, f32)> {
        if self.passes.is_there() { self.passes.shadow_loads() } else { vec![] }
    }
}
pub(crate) fn things(v: &View) -> &[Instance] {
    &v.instances[..v.instances.len().min(MAX_INST as usize)]
}

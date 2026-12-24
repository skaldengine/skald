//! Die Pipelines ferner Bäume. Gebaut werden sie erst, wenn eine Szene welche hat.
use crate::frame::pipes::solid;
use anyhow::Result;
use skald_gpu::{Pipe, PipeDesc, Pipelines, vk};

pub struct Pipes {
    pub(super) bake: Pipe,
    pub draw: Pipe,
    pub resolve: Pipe,
}
impl Pipes {
    pub fn new(pl: &mut Pipelines) -> Self {
        use vk::ShaderStageFlags as S;
        let file = "portrait.slang";
        let entries = vec![("ms_portrait", S::MESH_EXT), ("fs_portrait", S::FRAGMENT)];
        Self {
            bake: pl.later(PipeDesc::compute("portrait_bake.slang", "bake")),
            draw: pl.later(solid("portraits", file, entries, vec![vk::Format::R32_UINT])),
            resolve: pl.later(PipeDesc::compute(file, "resolve_portrait")),
        }
    }
    /// Gleich kommen ferne Bäume ins Bild
    pub fn want(&self, pl: &mut Pipelines) -> Result<()> {
        pl.wake([self.bake, self.draw, self.resolve].into_iter())
    }
}

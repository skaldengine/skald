use super::{Last, Targets, eye::Eye};
use crate::View;
use skald_gpu::Pipelines;

pub struct Ctx<'a> {
    pub(super) v: &'a View,
    pub(super) t: &'a Targets,
    pub(super) pl: &'a Pipelines,
    pub(super) f: u64,
    pub(super) cur: usize,
    pub(super) old: usize,
    pub(super) eye: &'a Eye,
    pub(super) last: &'a Last,
    pub(super) reset: u32,
    pub(super) expo: u64,
    pub(super) crowd: f32,
    pub(super) skin: u32,
    pub(super) tests: u64,
    pub(super) looks: [u32; 6],
}

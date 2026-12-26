mod block;
mod carry;
mod hand;
mod pipes;
mod tape;
#[cfg(test)]
mod tests;

pub use hand::Hand;
pub use pipes::pipe_descs;
pub use tape::{Line, Tape};

use crate::{Buffer, Cmd, Image, Pipe, Pipelines};
use skald_draw::{Go, Pass};

#[derive(Clone, Copy)]
pub enum Bind<'a> {
    At(u64),
    Whole(&'a Buffer),
}
impl From<u64> for Bind<'_> {
    fn from(at: u64) -> Self {
        Self::At(at)
    }
}
impl<'a> From<&'a Buffer> for Bind<'a> {
    fn from(b: &'a Buffer) -> Self {
        Self::Whole(b)
    }
}

pub struct Bound<'a> {
    pub buffers: &'a [Bind<'a>],
    pub images: &'a [&'a Image],
}

pub struct Steps {
    pass: Pass,
    pipes: Vec<Pipe>,
}
impl Steps {
    pub fn new(pl: &mut Pipelines, pass: Pass) -> Self {
        let pipes = pipe_descs(&pass).into_iter().map(|d| pl.add(d)).collect();
        Self { pass, pipes }
    }
    pub fn later(pl: &mut Pipelines, pass: Pass) -> Self {
        let pipes = pipe_descs(&pass).into_iter().map(|d| pl.later(d)).collect();
        Self { pass, pipes }
    }
    pub fn pipes(&self) -> &[Pipe] {
        &self.pipes
    }
    pub fn record<V: bytemuck::NoUninit>(&self, cmd: &Cmd, pl: &Pipelines, bound: &Bound, jobs: &[(Go, V)]) {
        carry::out(cmd, &self.pass, |job| pl.get(self.pipes[job]), bound, jobs);
    }
}

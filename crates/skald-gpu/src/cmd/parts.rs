use super::Cmd;
use crate::{Gpu, PipeDesc};
use ash::vk;
use std::sync::atomic::Ordering;

#[derive(Clone, Debug, PartialEq)]
pub struct PartTime {
    pub pass: String,
    pub part: &'static str,
    pub program: String,
    pub ms: f32,
}
pub(crate) struct Split {
    pub time: PartTime,
    pub first: u32,
}

impl Gpu {
    pub fn take_apart(&self, on: bool) {
        self.apart.store(on, Ordering::Relaxed);
    }
}
impl Cmd {
    pub fn part<R>(&mut self, part: &'static str, of: &PipeDesc, f: impl FnOnce(&mut Self) -> R) -> R {
        let Some(pass) = self.pass.clone() else { return f(self) };
        let first = self.next_query;
        if first + 1 >= 256 {
            return f(self);
        }
        self.next_query += 2;
        self.barrier();
        self.stamp(first);
        let r = f(self);
        self.stamp(first + 1);
        let program = format!("{} [{}]", of.file, of.name);
        self.splits.push(Split { time: PartTime { pass, part, program, ms: 0.0 }, first });
        r
    }
    fn stamp(&self, query: u32) {
        let all = vk::PipelineStageFlags2::ALL_COMMANDS;
        unsafe { self.gpu.dev.cmd_write_timestamp2(self.raw(), all, self.queries, query) };
    }
}

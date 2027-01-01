mod aside;
mod compute;
mod copy;
mod data;
mod draw;
mod parts;
mod patch;
mod rays;
mod submit;
mod sync;

pub(crate) use aside::Lanes;
pub use draw::Attach;
pub use parts::PartTime;
pub(crate) use parts::Split;
pub(crate) use sync::{ANY, Due, SIDE, change, everything, transition, transition_on};

use crate::{Gpu, pipeline::MOST};
use ash::vk;
use data::Room;
use std::{
    cell::{Cell, RefCell},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub struct Cmd {
    pub gpu: Arc<Gpu>,
    raw: vk::CommandBuffer,
    due: RefCell<Due>,
    pub(crate) idx: usize,
    queries: vk::QueryPool,
    next_query: u32,
    room: RefCell<Room>,
    more: Cell<usize>,
    scopes: Vec<(String, u32, u32)>,
    splits: Vec<Split>,
    pass: Option<String>,
    parts: Vec<aside::Part>,
    parts_main: usize,
    sides: u32,
    joined: u32,
    on_side: bool,
    pub(crate) sent: Arc<AtomicBool>,
}

impl Cmd {
    pub fn sent(&self) -> Arc<AtomicBool> {
        self.sent.clone()
    }
    pub fn raw(&self) -> vk::CommandBuffer {
        self.settle();
        self.raw
    }
    fn push(&self, p: vk::Pipeline, b: &[u8]) {
        assert!(b.len() <= MOST);
        let b = &self.gpu.never_null(p, b);
        unsafe { self.gpu.dev.cmd_push_constants(self.raw, self.gpu.layout, vk::ShaderStageFlags::ALL, 0, b) };
    }
    pub fn rebind(&self) {
        for bp in [vk::PipelineBindPoint::COMPUTE, vk::PipelineBindPoint::GRAPHICS] {
            unsafe { self.gpu.dev.cmd_bind_descriptor_sets(self.raw, bp, self.gpu.layout, 0, &[self.gpu.set], &[]) };
        }
    }
    pub fn mark(&self, name: &str) {
        self.gpu.step(self.raw, name);
    }
    pub fn scope<R>(&mut self, name: &'static str, f: impl FnOnce(&mut Self) -> R) -> R {
        skald_work::part!(name);
        self.scope_as(name, f)
    }
    pub fn scope_as<R>(&mut self, name: &str, f: impl FnOnce(&mut Self) -> R) -> R {
        let q = self.next_query;
        self.next_query += 2;
        let on = q + 1 < 256;
        self.gpu.step(self.raw, name);
        let now = self.gpu.apart.load(Ordering::Relaxed).then(|| name.into());
        let before = std::mem::replace(&mut self.pass, now);
        unsafe {
            if on {
                self.gpu.dev.cmd_write_timestamp2(self.raw, vk::PipelineStageFlags2::ALL_COMMANDS, self.queries, q);
            }
            let r = f(self);
            self.pass = before;
            if on {
                self.gpu.dev.cmd_write_timestamp2(self.raw, vk::PipelineStageFlags2::ALL_COMMANDS, self.queries, q + 1);
                self.scopes.push((name.to_string(), q, q + 1));
            }
            r
        }
    }
}

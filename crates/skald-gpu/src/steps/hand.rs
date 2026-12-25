use crate::{Attach, Buffer, Cmd, Image, Use};
use ash::vk;

pub trait Hand: Sized {
    fn using(&self, img: &Image, to: Use);
    fn barrier(&self);
    fn compute(&self, pipe: vk::Pipeline, block: &[u8], groups: [u32; 3]);
    fn compute_counted(&self, pipe: vk::Pipeline, block: &[u8], count: &Buffer, offset: u64);
    fn render(&self, colors: &[Attach], depth: Option<Attach>, draws: impl FnOnce(&Self));
    fn bind(&self, pipe: vk::Pipeline, block: &[u8]);
    fn draw(&self, corners: u32, copies: u32);
    fn draw_counted(&self, count: &Buffer, offset: u64);
}

impl Hand for Cmd {
    fn using(&self, img: &Image, to: Use) {
        self.using(img, to);
    }
    fn barrier(&self) {
        self.barrier();
    }
    fn compute(&self, pipe: vk::Pipeline, block: &[u8], groups: [u32; 3]) {
        self.dispatch_bytes(pipe, block, groups);
    }
    fn compute_counted(&self, pipe: vk::Pipeline, block: &[u8], count: &Buffer, offset: u64) {
        self.dispatch_indirect_bytes(pipe, block, count, offset);
    }
    fn render(&self, colors: &[Attach], depth: Option<Attach>, draws: impl FnOnce(&Self)) {
        self.render(colors, depth, draws);
    }
    fn bind(&self, pipe: vk::Pipeline, block: &[u8]) {
        self.bind_bytes(pipe, block);
    }
    fn draw(&self, corners: u32, copies: u32) {
        self.draw(corners, copies);
    }
    fn draw_counted(&self, count: &Buffer, offset: u64) {
        self.draw_indirect(count, offset);
    }
}

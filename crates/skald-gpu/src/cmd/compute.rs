//! Rechenschritte starten.
use super::Cmd;
use crate::Buffer;
use ash::vk;

impl Cmd {
    pub fn dispatch<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P, g: [u32; 3]) {
        self.dispatch_bytes(pipe, bytemuck::bytes_of(p), g);
    }
    pub(crate) fn dispatch_bytes(&self, pipe: vk::Pipeline, p: &[u8], g: [u32; 3]) {
        self.gpu.step_pipe(self.raw, pipe);
        self.push(p);
        unsafe {
            self.gpu.dev.cmd_bind_pipeline(self.raw, vk::PipelineBindPoint::COMPUTE, pipe);
            self.gpu.dev.cmd_dispatch(self.raw(), g[0], g[1], g[2]);
        }
    }
    /// Dispatch über eine Pixelfläche mit 8×8-Gruppen.
    pub fn dispatch_px<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P, w: u32, h: u32) {
        self.dispatch(pipe, p, [w.div_ceil(8), h.div_ceil(8), 1]);
    }
    pub fn dispatch_indirect<P: bytemuck::NoUninit>(&self, pipe: vk::Pipeline, p: &P, b: &Buffer, offset: u64) {
        self.dispatch_indirect_bytes(pipe, bytemuck::bytes_of(p), b, offset);
    }
    pub(crate) fn dispatch_indirect_bytes(&self, pipe: vk::Pipeline, p: &[u8], b: &Buffer, offset: u64) {
        self.gpu.step_pipe(self.raw, pipe);
        self.push(p);
        unsafe {
            self.gpu.dev.cmd_bind_pipeline(self.raw, vk::PipelineBindPoint::COMPUTE, pipe);
            self.gpu.dev.cmd_dispatch_indirect(self.raw(), b.raw, offset);
        }
    }
}

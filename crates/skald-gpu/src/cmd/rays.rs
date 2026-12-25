//! Strahlen über eine Strahlen-Pipeline losschicken.
use super::Cmd;
use crate::Rays;
use ash::vk;

impl Cmd {
    /// Je Bildpunkt einen Strahl losschicken
    pub fn trace<P: bytemuck::NoUninit>(&self, r: &Rays, p: &P, w: u32, h: u32) {
        let Some(rt) = &self.gpu.rays else { return };
        self.push(bytemuck::bytes_of(p));
        let none = vk::StridedDeviceAddressRegionKHR::default();
        unsafe {
            self.gpu.dev.cmd_bind_pipeline(self.raw, vk::PipelineBindPoint::RAY_TRACING_KHR, r.raw);
            rt.cmd_trace_rays(self.raw(), &r.parts[0], &r.parts[1], &r.parts[2], &none, w, h, 1);
        }
    }
}

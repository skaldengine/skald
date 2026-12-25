//! Weggeworfenes: Freigegeben wird erst, wenn kein Bild auf der Karte es mehr braucht.
use super::{Buffer, Gpu, Image, turns::Held};
use ash::vk;
use gpu_allocator::vulkan::Allocation;
use parking_lot::Mutex;
use std::sync::Arc;

/// Hier landet alles, was wegfällt, egal auf welchem Thread
pub(crate) type Bin = Arc<Mutex<Vec<Garbage>>>;

pub(crate) enum Garbage {
    Buffer(vk::Buffer, Allocation),
    Image(vk::Image, Vec<vk::ImageView>, Held, u32, Vec<u32>),
    Pipeline(vk::Pipeline),
    Accel(vk::AccelerationStructureKHR),
}

impl Gpu {
    /// Dasselbe wie fallenlassen, nur deutlicher
    pub fn destroy_buffer(&self, b: Buffer) {
        drop(b);
    }
    /// Sofort freigeben: nur für Buffer, die kein Bild mehr benutzt
    pub(crate) fn free_buffer(&self, mut b: Buffer) {
        if let Some(a) = b.alloc.take() {
            self.collect(vec![Garbage::Buffer(b.raw, a)]);
        }
    }
    pub fn destroy_image(&self, i: Image) {
        drop(i);
    }
    pub(crate) fn destroy_pipeline(&self, p: vk::Pipeline) {
        self.garbage.lock().push(Garbage::Pipeline(p));
    }

    /// Alles Weggeworfene sofort freigeben. Nur zwischen zwei Bildern aufrufen.
    pub fn flush(&self) {
        self.wait_idle();
        let g = std::mem::take(&mut *self.garbage.lock());
        self.collect(g);
    }
    pub(crate) fn collect(&self, g: Vec<Garbage>) {
        unsafe {
            for g in g {
                match g {
                    Garbage::Buffer(b, a) => {
                        self.dev.destroy_buffer(b, None);
                        let _ = self.alloc.lock().free(a);
                    }
                    Garbage::Image(i, v, a, tex, rw) => {
                        for v in v {
                            self.dev.destroy_image_view(v, None);
                        }
                        self.dev.destroy_image(i, None);
                        a.last().into_iter().for_each(|a| drop(self.alloc.lock().free(a)));
                        self.sampled.lock().free.push(tex);
                        self.storage.lock().free.extend(rw);
                    }
                    Garbage::Pipeline(p) => self.dev.destroy_pipeline(p, None),
                    Garbage::Accel(a) => {
                        if let Ok(rt) = self.rt() {
                            rt.destroy_acceleration_structure(a, None);
                        }
                    }
                }
            }
        }
    }
}

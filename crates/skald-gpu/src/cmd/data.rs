use super::Cmd;
use crate::Buffer;
use ash::vk;
use gpu_allocator::MemoryLocation;

const MORE: u64 = 16 << 20;

pub(super) struct Room {
    raw: vk::Buffer,
    addr: u64,
    to: *mut u8,
    size: u64,
    used: u64,
}
impl Room {
    pub fn new(b: &mut Buffer) -> Self {
        Self { raw: b.raw, addr: b.addr, to: b.mapped().as_mut_ptr(), size: b.size, used: 0 }
    }
}
pub(super) struct Put {
    pub addr: u64,
    pub raw: vk::Buffer,
    pub at: u64,
}
impl Cmd {
    pub fn data<T: bytemuck::NoUninit>(&self, d: &[T]) -> u64 {
        self.put(d).addr
    }
    pub(super) fn put<T: bytemuck::NoUninit>(&self, d: &[T]) -> Put {
        let b: &[u8] = bytemuck::cast_slice(d);
        let size = (b.len() as u64).next_multiple_of(64);
        let mut r = self.room.borrow_mut();
        if r.used + size > r.size {
            *r = self.another(size);
        }
        let at = r.used;
        r.used += size;
        #[allow(
            unsafe_code,
            reason = "the piece has `size` bytes behind `at`, only this thread writes into this frame"
        )]
        unsafe {
            std::ptr::copy_nonoverlapping(b.as_ptr(), r.to.add(at as usize), b.len())
        };
        Put { addr: r.addr + at, raw: r.raw, at }
    }
    fn another(&self, size: u64) -> Room {
        let mut f = self.gpu.frames[self.idx].lock();
        let k = self.more.replace(self.more.get() + 1);
        if f.more.get(k).is_none_or(|b| b.size < size) {
            let b = self.gpu.buffer("frame ring, more", size.max(MORE), MemoryLocation::CpuToGpu);
            let b = b.unwrap_or_else(|e| panic!("the memory for one frame is full: {e:#}"));
            f.more.truncate(k);
            f.more.push(b);
        }
        Room::new(&mut f.more[k])
    }
}

//! Speicher für Daten, die nur ein Bild lang gelten. Reicht er nicht, etwa für vier Kameras in einer vollen Szene, kommen
//! weitere Stücke dazu. Sie bleiben, solange die nächsten Bilder sie auch brauchen.
use super::Cmd;
use crate::Buffer;
use ash::vk;
use gpu_allocator::MemoryLocation;

/// So groß ist ein weiteres Stück mindestens
const MORE: u64 = 16 << 20;

/// Das Stück, in das gerade geschrieben wird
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
/// Wo etwas liegt: Adresse für Shader, Buffer und Stelle darin für Kopierbefehle
pub(super) struct Put {
    pub addr: u64,
    pub raw: vk::Buffer,
    pub at: u64,
}
impl Cmd {
    /// Daten nur für diesen Frame, Rückgabe ist die GPU-Adresse.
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
    /// Das nächste Stück, in das `size` Bytes passen
    fn another(&self, size: u64) -> Room {
        let mut f = self.gpu.frames[self.idx].lock();
        let k = self.more.replace(self.more.get() + 1);
        if f.more.get(k).is_none_or(|b| b.size < size) {
            let b = self.gpu.buffer("frame ring, more", size.max(MORE), MemoryLocation::CpuToGpu);
            let b = b.unwrap_or_else(|e| panic!("the memory for one frame is full: {e:#}"));
            // Ein zu kleines hat dieses Bild noch nicht benutzt
            f.more.truncate(k);
            f.more.push(b);
        }
        Room::new(&mut f.more[k])
    }
}

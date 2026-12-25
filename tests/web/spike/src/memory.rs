use std::{
    alloc::{GlobalAlloc, Layout},
    ffi::c_void,
    ptr::null_mut,
};

unsafe extern "C" {
    fn posix_memalign(to: *mut *mut c_void, align: usize, size: usize) -> i32;
    fn free(at: *mut c_void);
}

struct Shared;

#[global_allocator]
static SHARED: Shared = Shared;

// SAFETY: posix_memalign returns memory of the wanted size and alignment or an error, free takes exactly that back
unsafe impl GlobalAlloc for Shared {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let mut at = null_mut();
        let failed = unsafe { posix_memalign(&mut at, l.align().max(size_of::<usize>()), l.size()) } != 0;
        if failed { null_mut() } else { at.cast() }
    }
    unsafe fn dealloc(&self, at: *mut u8, _: Layout) {
        unsafe { free(at.cast()) }
    }
}

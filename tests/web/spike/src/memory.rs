use std::{
    alloc::{GlobalAlloc, Layout},
    ffi::c_void,
    ptr::null_mut,
};

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn realloc(at: *mut c_void, size: usize) -> *mut c_void;
    fn posix_memalign(to: *mut *mut c_void, align: usize, size: usize) -> i32;
    fn free(at: *mut c_void);
}

const USUAL: usize = 8;

struct Shared;

#[global_allocator]
static SHARED: Shared = Shared;

// SAFETY: the C library returns memory of the wanted size and alignment or an error, free takes exactly that back
unsafe impl GlobalAlloc for Shared {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() <= USUAL {
            return unsafe { malloc(l.size()) }.cast();
        }
        let mut at = null_mut();
        let failed = unsafe { posix_memalign(&mut at, l.align(), l.size()) } != 0;
        if failed { null_mut() } else { at.cast() }
    }
    unsafe fn dealloc(&self, at: *mut u8, _: Layout) {
        unsafe { free(at.cast()) }
    }
    unsafe fn realloc(&self, at: *mut u8, l: Layout, size: usize) -> *mut u8 {
        if l.align() <= USUAL {
            return unsafe { realloc(at.cast(), size) }.cast();
        }
        unsafe {
            let new = self.alloc(Layout::from_size_align_unchecked(size, l.align()));
            if !new.is_null() {
                new.copy_from_nonoverlapping(at, l.size().min(size));
                self.dealloc(at, l);
            }
            new
        }
    }
}

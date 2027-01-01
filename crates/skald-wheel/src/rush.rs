#[cfg(windows)]
pub(crate) fn rush(on: bool) -> bool {
    use std::ffi::c_void;
    const QUICK: i32 = 1;
    const LOW: [u32; 2] = [0x40, 0x4000];
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetPriorityClass(process: *mut c_void) -> u32;
        fn GetCurrentThread() -> *mut c_void;
        fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32;
    }
    if on && LOW.contains(&unsafe { GetPriorityClass(GetCurrentProcess()) }) {
        return false;
    }
    unsafe { SetThreadPriority(GetCurrentThread(), if on { QUICK } else { 0 }) };
    on
}
#[cfg(not(windows))]
pub(crate) fn rush(on: bool) -> bool {
    on
}

#[cfg(windows)]
pub(crate) fn rush(on: bool) {
    const QUICK: i32 = 2;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut std::ffi::c_void;
        fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
    }
    unsafe { SetThreadPriority(GetCurrentThread(), if on { QUICK } else { 0 }) };
}
#[cfg(not(windows))]
pub(crate) fn rush(_: bool) {}

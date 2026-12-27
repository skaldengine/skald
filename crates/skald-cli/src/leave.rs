pub fn end(code: i32) -> ! {
    if skald_gpu::is_making() {
        log::info!("The graphics driver is still at work, the rest follows at the next start");
        skald_gpu::keep_pipelines();
        at_once(code);
    }
    std::process::exit(code)
}

#[cfg(windows)]
fn at_once(code: i32) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn TerminateProcess(process: *mut std::ffi::c_void, code: u32) -> i32;
    }
    unsafe { TerminateProcess(GetCurrentProcess(), code as u32) };
}
#[cfg(unix)]
fn at_once(code: i32) {
    unsafe extern "C" {
        fn _exit(code: i32) -> !;
    }
    unsafe { _exit(code) }
}

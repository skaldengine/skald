use skald_gpu::fault::{Pointers, describe, is_ours};
use std::{
    ffi::c_void,
    fs::{File, OpenOptions},
    io::{self, Write},
    os::windows::io::AsRawHandle,
    path::Path,
    ptr::null,
};

#[repr(C, packed(4))]
struct Info {
    thread: u32,
    pointers: *const Pointers,
    client: i32,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetUnhandledExceptionFilter(f: unsafe extern "system" fn(*const Pointers) -> i32) -> *const c_void;
    fn GetCurrentThreadId() -> u32;
    fn GetCurrentProcess() -> *mut c_void;
}
#[link(name = "dbghelp")]
unsafe extern "system" {
    fn MiniDumpWriteDump(
        process: *mut c_void,
        pid: u32,
        file: *mut c_void,
        kind: u32,
        exception: *const Info,
        user: *const c_void,
        callback: *const c_void,
    ) -> i32;
}
const WITH_THREADS: u32 = 0x1000;

pub fn watch() {
    unsafe { SetUnhandledExceptionFilter(died) };
}
unsafe extern "system" fn died(p: *const Pointers) -> i32 {
    let made = skald_gpu::remember_death(is_ours(unsafe { &*p }));
    let made = made.map_or(String::new(), |m| format!("\nThe graphics driver was making {m}"));
    if let Some(dir) = super::record(&format!("The program died with {}{made}", describe(unsafe { &*p })))
        && let Err(e) = unsafe { write(p, &dir.join("crash.dmp")) }
        && let Ok(mut f) = OpenOptions::new().append(true).open(dir.join("crash.txt"))
    {
        writeln!(f, "\ncrash.dmp could not be written: {e}").ok();
    }
    0
}
unsafe fn write(p: *const Pointers, to: &Path) -> io::Result<()> {
    let f = File::create(to)?;
    let done = unsafe {
        let i = Info { thread: GetCurrentThreadId(), pointers: p, client: 0 };
        MiniDumpWriteDump(GetCurrentProcess(), std::process::id(), f.as_raw_handle(), WITH_THREADS, &i, null(), null())
    };
    if done != 0 {
        return Ok(());
    }
    let e = io::Error::last_os_error();
    drop(f);
    std::fs::remove_file(to).ok();
    Err(e)
}

#[test]
fn the_exception_lies_where_windows_looks_for_it() {
    assert_eq!((std::mem::size_of::<Info>(), std::mem::offset_of!(Info, pointers)), (16, 4));
}

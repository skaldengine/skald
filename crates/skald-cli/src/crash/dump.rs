//! Speicherabbild unter Windows, wenn das Programm an einem Zugriffsfehler stirbt, zum Beispiel im Grafiktreiber.
//! Es enthält die Aufrufketten der Threads, keine Spieldaten. Öffnen: Visual Studio oder WinDbg.
use std::{ffi::c_void, os::windows::io::AsRawHandle, ptr::null};

#[repr(C)]
struct Record {
    code: u32,
    flags: u32,
    next: *const Record,
    address: *const c_void,
}
#[repr(C)]
struct Pointers {
    record: *const Record,
    context: *const c_void,
}
#[repr(C)]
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

pub fn watch() {
    unsafe { SetUnhandledExceptionFilter(died) };
}
unsafe extern "system" fn died(p: *const Pointers) -> i32 {
    let (code, at) = unsafe { ((*(*p).record).code, (*(*p).record).address) };
    if let Some(dir) = super::record(&format!("The program died with code {code:#010x} at {at:p}"))
        && let Ok(f) = std::fs::File::create(dir.join("crash.dmp"))
    {
        let i = Info { thread: unsafe { GetCurrentThreadId() }, pointers: p, client: 0 };
        // 0x1000 = auch Startzeit und Priorität der Threads, sonst nur Aufrufketten
        unsafe {
            MiniDumpWriteDump(GetCurrentProcess(), std::process::id(), f.as_raw_handle(), 0x1000, &i, null(), null())
        };
    }
    // Danach beendet Windows das Programm wie gewohnt
    0
}

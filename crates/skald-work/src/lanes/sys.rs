//! Was nur das Betriebssystem weiß: auf welchem Kern dieser Thread gerade läuft, und wie viel alle zusammen rechneten.

#[cfg(windows)]
pub fn core() -> u16 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessorNumber() -> u32;
    }
    unsafe { GetCurrentProcessorNumber() as u16 }
}
#[cfg(target_os = "linux")]
pub fn core() -> u16 {
    unsafe extern "C" {
        fn sched_getcpu() -> i32;
    }
    unsafe { sched_getcpu().max(0) as u16 }
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn core() -> u16 {
    0
}

/// Rechenzeit aller Threads seit dem Start (ns). Auf Windows zählt sie in Stufen von 16 ms
#[cfg(windows)]
pub fn burned() -> u64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessTimes(process: isize, made: *mut u64, end: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }
    let (mut made, mut end, mut kernel, mut user) = (0, 0, 0, 0);
    // Schreibt je einen FILETIME, zwei Hälften zu 32 Bit: eine Zahl in Schritten von 100 ns
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut made, &mut end, &mut kernel, &mut user) };
    (kernel + user) * 100
}
#[cfg(unix)]
pub fn burned() -> u64 {
    crate::clock::process()
}
#[cfg(not(any(windows, unix)))]
pub fn burned() -> u64 {
    0
}

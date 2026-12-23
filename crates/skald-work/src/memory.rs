//! Speicher des ganzen Programms, wie ihn das Betriebssystem sieht: auch was C++, Treiber und Threads halten.

/// Alles in Bytes. 0, wenn das System es nicht verrät
#[derive(Clone, Copy, Debug, Default)]
pub struct Ram {
    /// Was nur diesem Programm gehört. Ist das bei allen zusammen aufgebraucht, stürzen Programme ab
    pub private: u64,
    /// Was davon und von gemeinsamen Dateien gerade wirklich im Speicher liegt
    pub resident: u64,
    /// Das meiste, das je im Speicher lag
    pub peak: u64,
}

#[cfg(windows)]
pub fn ram() -> Ram {
    /// PROCESS_MEMORY_COUNTERS_EX
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak: usize,
        resident: usize,
        pools: [usize; 4],
        pagefile: usize,
        peak_pagefile: usize,
        private: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, out: *mut Counters, size: u32) -> i32;
    }
    let size = std::mem::size_of::<Counters>() as u32;
    let mut c = Counters { size, ..Default::default() };
    // Schreibt höchstens `size` Bytes in `c`
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size) };
    Ram { private: c.private as u64, resident: c.resident as u64, peak: c.peak as u64 }
}
#[cfg(not(windows))]
pub fn ram() -> Ram {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kb = |key: &str| {
        let line = text.lines().find_map(|l| l.strip_prefix(key));
        line.and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok()).unwrap_or(0) << 10
    };
    Ram { private: kb("VmData"), resident: kb("VmRSS"), peak: kb("VmHWM") }
}

/// Was der ganze Rechner noch hergibt, in Bytes. Auf Windows zählt auch, was Programme nur versprochen bekamen: Ist
/// das aufgebraucht, scheitert jede Anforderung, obwohl noch Speicher frei ist
#[cfg(windows)]
pub fn free() -> u64 {
    /// MEMORYSTATUSEX
    #[repr(C)]
    #[derive(Default)]
    struct Status {
        size: u32,
        load: u32,
        total: u64,
        free: u64,
        promised_total: u64,
        promised_free: u64,
        rest: [u64; 3],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(out: *mut Status) -> i32;
    }
    let mut s = Status { size: std::mem::size_of::<Status>() as u32, ..Default::default() };
    match unsafe { GlobalMemoryStatusEx(&mut s) } {
        0 => u64::MAX,
        _ => s.free.min(s.promised_free),
    }
}
#[cfg(not(windows))]
pub fn free() -> u64 {
    let text = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let line = text.lines().find_map(|l| l.strip_prefix("MemAvailable:"));
    line.and_then(|l| l.split_whitespace().next()?.parse::<u64>().ok()).map_or(u64::MAX, |kb| kb << 10)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::{Mutex, PoisonError};
    /// Wer den Speicher des ganzen Prozesses misst, tut das allein
    pub static ALONE: Mutex<()> = Mutex::new(());
    #[test]
    fn a_large_block_shows_up() {
        let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
        let before = ram();
        let v = std::hint::black_box(vec![1u8; 80 << 20]);
        let now = ram();
        assert!(now.resident > before.resident + (60 << 20) && now.private > before.private + (60 << 20), "{now:?}");
        assert!(now.peak >= now.resident);
        assert!(free() > 1 << 20);
        drop(v);
    }
}

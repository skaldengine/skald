mod again;
mod bare;
#[cfg(windows)]
mod dump;
mod frills;
mod trail;
mod ways;

pub use frills::{drawn_with, left_out};
pub use trail::Trail;

use crate::logger;
use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::{SystemTime, UNIX_EPOCH},
};

const KEEP: usize = 10;
static DIR: OnceLock<PathBuf> = OnceLock::new();
static CARD: Mutex<String> = Mutex::new(String::new());
static WROTE: Mutex<Option<String>> = Mutex::new(None);
static DONE: AtomicBool = AtomicBool::new(false);

pub fn watch(dir: &Path) {
    if DIR.set(dir.into()).is_err() {
        return;
    }
    if again::asked(dir) {
        log::warn!(
            "The graphics card stopped working last time. This start watches every step, which is a little slower, \
             and says which one it was if it happens again."
        );
        skald_gpu::watch_steps();
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        usual(p);
        let trace = std::backtrace::Backtrace::force_capture();
        let who = std::thread::current().name().unwrap_or("unnamed").to_string();
        record(&format!("Thread '{who}': {p}\n\n{trace}"));
    }));
    #[cfg(windows)]
    dump::watch();
}
pub fn card(gpu: &skald_gpu::Gpu, window: bool) {
    ways::choose(gpu);
    frills::choose(gpu, window);
    if let Ok(mut c) = CARD.lock() {
        *c = format!("{} ({}), menus: {:?}", gpu.limits.name, gpu.limits.driver, gpu.menus());
    }
}
pub fn record(why: &str) -> Option<PathBuf> {
    let root = DIR.get()?;
    if DONE.swap(true, Relaxed) {
        return None;
    }
    let dir = root.join(name(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())));
    std::fs::create_dir_all(&dir).ok()?;
    let card = CARD.try_lock().map(|c| c.clone()).unwrap_or_default();
    let text = format!("Skald {}\n{card}\n\n{why}\n\nLast messages\n{}", env!("CARGO_PKG_VERSION"), logger::last());
    let file = dir.join("crash.txt");
    std::fs::write(&file, bare::text(&text)).ok()?;
    if let Ok(mut w) = WROTE.try_lock() {
        *w = Some(bare::text(&file.display().to_string()));
    }
    if let Some(f) = trail::now(root) {
        std::fs::copy(f, dir.join("last.replay")).ok();
    }
    eprintln!("The crash was recorded in {}", dir.display());
    let old = folders(root);
    for p in old.iter().rev().skip(KEEP) {
        std::fs::remove_dir_all(p).ok();
    }
    Some(dir)
}
pub fn watch_next() {
    if let Some(root) = DIR.get() {
        again::next(root);
    }
}
pub fn full(text: &str) -> String {
    let wrote = WROTE.try_lock().ok().and_then(|w| w.clone());
    let place = wrote.map_or(String::new(), |w| format!("\n\nMore about it is in {w}"));
    bare::text(text) + &place
}
pub fn lost_card(e: &anyhow::Error) -> bool {
    let text = format!("{e:#}");
    ["DEVICE_LOST", "device has been lost", "graphics card stopped working"].iter().any(|s| text.contains(s))
}
pub fn failed(e: &anyhow::Error) -> Option<String> {
    let text = format!("{e:#}");
    let signs = ["OUT_OF_DEVICE_MEMORY", "device memory allocation has failed", "does not fit into memory"];
    let lost = lost_card(e);
    if lost {
        watch_next();
    }
    if lost || signs.iter().any(|s| text.contains(s)) {
        record(&format!("The graphics card stopped answering: {text}"));
    }
    lost.then(|| ways::lost(&text).or_else(|| frills::lost(&text))).flatten()
}
pub fn folders(root: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path());
    let mut v: Vec<_> = all.filter(|p| p.join("crash.txt").exists()).collect();
    v.sort();
    v
}

pub fn name(secs: u64) -> String {
    let (days, s) = ((secs / 86400) as i64, secs % 86400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}_{:02}-{:02}-{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_dates() {
        assert_eq!(name(0), "1970-01-01_00-00-00");
        assert_eq!(name(951_782_400), "2000-02-29_00-00-00");
        assert_eq!(name(1_798_012_509), "2026-12-23_07-55-09");
    }
}

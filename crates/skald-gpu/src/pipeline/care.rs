use crate::Gpu;
use parking_lot::Mutex;
use std::{
    fs,
    path::{Path, PathBuf},
    thread::{ThreadId, current},
};

static OPEN: Mutex<Vec<(PathBuf, String, ThreadId)>> = Mutex::new(vec![]);

pub(super) struct Making(PathBuf);
impl Making {
    pub fn new(gpu: &Gpu, driver: &Path) -> Self {
        let file = file(driver);
        OPEN.lock().push((file.clone(), who(gpu), current().id()));
        Self(file)
    }
}
impl Drop for Making {
    fn drop(&mut self) {
        let mut all = OPEN.lock();
        if let Some(i) = all.iter().position(|o| o.0 == self.0 && o.2 == current().id()) {
            all.swap_remove(i);
        }
    }
}
fn file(driver: &Path) -> PathBuf {
    driver.with_extension("careful")
}
fn who(gpu: &Gpu) -> String {
    format!("Skald {}, {}, {}", env!("CARGO_PKG_VERSION"), gpu.limits.name, gpu.limits.driver)
}

pub fn is_making() -> bool {
    crate::LOAD.is_busy() || OPEN.try_lock().is_none_or(|all| !all.is_empty())
}
pub fn remember_death() {
    for (file, who, _) in OPEN.try_lock().iter().flat_map(|all| all.iter()).filter(|o| o.2 == current().id()) {
        file.parent().map(fs::create_dir_all);
        fs::write(file, who).ok();
    }
}
pub(super) fn needed(gpu: &Gpu, driver: &Path) -> bool {
    let file = file(driver);
    let yes = died_before(&file, &who(gpu));
    if yes {
        log::warn!(
            "The graphics driver died last time while it made pipelines, so Skald makes them one after the other and \
             without optimization now: this takes longer. After an update of the driver it tries the usual way again, \
             or delete {}.",
            file.display()
        );
    }
    yes
}
fn died_before(file: &Path, who: &str) -> bool {
    let Ok(text) = fs::read_to_string(file) else { return false };
    if text != who {
        fs::remove_file(file).ok();
    }
    text == who
}

#[test]
fn a_death_counts_until_the_driver_changes() {
    let driver = std::env::temp_dir().join(format!("skald_care_{}/pipelines.bin", std::process::id()));
    let file = file(&driver);
    assert!(!died_before(&file, "a card, driver 1"));
    OPEN.lock().push((file.clone(), "a card, driver 1".into(), current().id()));
    remember_death();
    drop(Making(file.clone()));
    assert!(died_before(&file, "a card, driver 1") && died_before(&file, "a card, driver 1"));
    assert!(!died_before(&file, "a card, driver 2") && !file.exists());
    fs::remove_dir_all(file.parent().unwrap()).ok();
}

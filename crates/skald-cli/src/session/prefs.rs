use skald_core::settings::{Saved, Settings};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub(super) struct Prefs {
    kept: Saved,
    wrote: Instant,
    stuck: bool,
}
impl Prefs {
    pub fn new(s: &Settings) -> Self {
        Self { kept: s.saved.clone(), wrote: Instant::now(), stuck: false }
    }
    pub fn keep(&mut self, s: &Settings, p: &Path, now: bool) {
        if s.saved == self.kept || (!now && self.wrote.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.wrote = Instant::now();
        let done = s.write(p);
        if let Some(e) = done.as_ref().err().filter(|_| !self.stuck) {
            log::warn!("The settings could not be saved, it is tried again every second: {e:#}");
        }
        self.stuck = done.is_err();
        if done.is_ok() {
            self.kept = s.saved.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_that_could_not_be_written_are_written_later() {
        let d = std::env::temp_dir().join(format!("skald_prefs_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::write(&d, "a file where the folder should be").unwrap();
        let (mut s, p) = (Settings::builtin(), d.join("settings.toml"));
        let mut prefs = Prefs::new(&s);
        s.saved.preset = "low".into();
        prefs.keep(&s, &p, true);
        std::fs::remove_file(&d).unwrap();
        prefs.keep(&s, &p, true);
        assert!(std::fs::read_to_string(&p).unwrap().contains("low"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}

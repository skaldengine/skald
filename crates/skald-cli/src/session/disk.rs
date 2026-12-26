use skald_work::{Aside, aside};
use std::{io::Result, path::PathBuf};

#[derive(Default)]
pub(super) struct Disk {
    work: Option<Aside<Result<()>>>,
    stuck: bool,
}
impl Disk {
    pub fn is_busy(&self) -> bool {
        self.work.is_some()
    }
    pub fn write(&mut self, p: PathBuf, text: Result<Vec<u8>>) {
        self.work = Some(aside("store", move || skald_files::save(&p, &text?)));
    }
    pub fn failed(&mut self, wait: bool) -> bool {
        let Some(work) = self.work.take_if(|w| wait || w.is_finished()) else { return false };
        let done = work.join().unwrap_or_else(|_| Err(std::io::Error::other("the thread that writes has stopped")));
        if let Some(e) = done.as_ref().err().filter(|_| !self.stuck) {
            log::warn!("The save file could not be written, it is tried again every second: {e}");
        }
        self.stuck = done.is_err();
        self.stuck
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_did_not_reach_the_disk_is_told_until_it_does() {
        let d = std::env::temp_dir().join(format!("skald_disk_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::write(&d, "a file where the folder should be").unwrap();
        let (mut disk, p) = (Disk::default(), d.join("store.json"));
        assert!(!disk.failed(true) && !disk.is_busy());
        disk.write(p.clone(), Ok(b"1".to_vec()));
        assert!(disk.is_busy() && disk.failed(true) && !disk.is_busy());
        std::fs::remove_file(&d).unwrap();
        disk.write(p.clone(), Ok(b"2".to_vec()));
        assert!(!disk.failed(true));
        assert_eq!(std::fs::read(&p).unwrap(), b"2");
        std::fs::remove_dir_all(&d).unwrap();
    }
}

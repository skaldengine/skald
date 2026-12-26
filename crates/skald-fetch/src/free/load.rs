use super::{Asset, Haven, Offer};
use crate::{
    disk,
    download::{Load, Told},
    fail::{At, Result},
    watch::{Progress, Stage},
};
use std::{
    fs,
    ops::ControlFlow,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Duration,
};

const DAY: Duration = Duration::from_secs(24 * 3600);
const AT_ONCE: usize = 8;
const MOST_PICTURE: u64 = 1 << 20;

pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(dir: PathBuf) -> Self {
        Self(dir)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        disk::remove(&self.0).ok();
    }
}

impl Haven<'_> {
    pub fn load(&self, asset: &Asset, offer: &Offer) -> Result<Scratch> {
        let net = self.online()?;
        let scratch = self.scratch(&asset.id)?;
        let (total, mut before) = (offer.bytes(), 0);
        for piece in &offer.pieces {
            let watch = |p: Progress| match p.stage {
                Stage::Waiting => (self.watch)(p),
                stage => (self.watch)(Progress { stage, done: before + p.done, total }),
            };
            let to = scratch.0.join(&piece.name);
            let load = Load { net, open: disk::open, url: &piece.url, login: None, to: &to, watch: &watch };
            load.exact(piece.size, Told::Md5(&piece.md5))?;
            before += piece.size;
        }
        Ok(scratch)
    }
    fn scratch(&self, id: &str) -> Result<Scratch> {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let work = self.at.join("work");
        for old in fs::read_dir(&work).into_iter().flatten().flatten() {
            let age = old.metadata().and_then(|m| m.modified()).ok().and_then(|at| at.elapsed().ok());
            if age.is_some_and(|age| age > DAY) {
                disk::remove(&old.path()).ok();
            }
        }
        let dir = work.join(format!("{id}-{}-{}", std::process::id(), COUNT.fetch_add(1, Relaxed)));
        fs::create_dir_all(&dir).at(&dir)?;
        Ok(Scratch(dir))
    }
    pub fn picture(&self, asset: &Asset) -> PathBuf {
        let mark = &disk::short(&asset.picture)[..8];
        self.at.join("pictures").join(format!("{}-{mark}.webp", asset.id))
    }
    pub fn pictures(&self, assets: &[&Asset]) {
        let Some(net) = self.net else { return };
        let missing = assets.iter().map(|a| (a.picture.as_str(), self.picture(a))).filter(|(_, to)| !to.is_file());
        let (all, next) = (&missing.collect::<Vec<_>>(), &AtomicUsize::new(0));
        std::thread::scope(|s| {
            for _ in 0..AT_ONCE.min(all.len()) {
                s.spawn(move || {
                    while let Some((url, to)) = all.get(next.fetch_add(1, Relaxed)) {
                        let watch = |_: Progress| ControlFlow::Continue(());
                        let load = Load { net, open: disk::open, url, login: None, to, watch: &watch };
                        load.loose(MOST_PICTURE).ok();
                    }
                });
            }
        });
    }
}

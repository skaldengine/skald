use super::{log::Log, report::report};
use crate::{engine::Img, session::Session};
use anyhow::Result;
use serde_json::Value;
use skald_core::input::Replay;
use skald_profile::Recording;
use skald_render::Snapshot;
use std::path::{Path, PathBuf};

const KEEP: usize = 20;
const PIECE: usize = 20_000;
const FRAMES: usize = 120;

pub struct Job {
    dir: PathBuf,
    report: Value,
    replay: Replay,
    until: usize,
    from: usize,
    shot: Option<Snapshot>,
    img: Option<Img>,
    frames: Option<Recording>,
}
impl Job {
    pub fn begin(root: &Path, s: &Session, log: &Log, k: usize, usual: f32) -> Result<Self> {
        let report = report(s, log, k, usual);
        let f = &log.frames[k];
        let dir = root.join(format!("{:04}-{}", next(root), f.scene));
        ::log::warn!(
            "Hitch: {:.0} ms instead of {usual:.0} ms. {}. Recorded in {}",
            f.real,
            report["causes"][0].as_str().unwrap_or(""),
            dir.display()
        );
        let (replay, from) = s.e.game.recording();
        let until = s.e.game.replay.frames.len();
        let (shot, frames) = (Some(s.e.r.snapshot()?), s.recording(FRAMES));
        Ok(Self { dir, report, replay, until, from, shot, img: None, frames })
    }
    pub fn collect(&mut self, s: &Session) -> bool {
        let all = &s.e.game.replay.frames;
        let at = self.from + self.replay.frames.len();
        let to = self.until.min(all.len()).min(at + PIECE);
        self.replay.frames.extend(all.get(at..to).unwrap_or_default().iter().cloned());
        let done = at + PIECE >= self.until || to <= at;
        if let Some(shot) = self.shot.take_if(|x| x.is_ready(&s.e.gpu)) {
            let (w, h, px) = shot.develop(&s.e.gpu);
            self.img = Some(Img { w, h, px });
        }
        if !done || self.shot.is_some() {
            return false;
        }
        let job = Self {
            dir: std::mem::take(&mut self.dir),
            report: self.report.take(),
            replay: std::mem::take(&mut self.replay),
            img: self.img.take(),
            frames: self.frames.take(),
            shot: None,
            from: self.from,
            until: self.until,
        };
        let write = move || {
            if let Err(e) = job.write() {
                ::log::warn!("The hitch could not be saved: {e:#}");
            }
        };
        std::thread::Builder::new().name("hitch".into()).spawn(write).ok();
        true
    }
    fn write(&self) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        self.replay.save(&self.dir.join("game.replay"))?;
        if let Some(i) = &self.img {
            i.save(&self.dir.join("picture.png"))?;
        }
        std::fs::write(self.dir.join("hitch.json"), serde_json::to_vec_pretty(&self.report)?)?;
        if let Some(r) = &self.frames {
            std::fs::write(self.dir.join("recording.json"), r.text()?)?;
        }
        let all = folders(self.dir.parent().unwrap_or(&self.dir));
        for (_, old) in all.iter().rev().skip(KEEP) {
            std::fs::remove_dir_all(old).ok();
        }
        Ok(())
    }
}

pub fn folders(root: &Path) -> Vec<(u32, PathBuf)> {
    let all = std::fs::read_dir(root).into_iter().flatten().flatten();
    let mut v: Vec<_> = all
        .filter_map(|e| Some((e.file_name().to_str()?.split_once('-')?.0.parse().ok()?, e.path())))
        .filter(|(_, p): &(u32, PathBuf)| p.is_dir())
        .collect();
    v.sort();
    v
}
fn next(root: &Path) -> u32 {
    folders(root).last().map_or(1, |l| l.0 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_continue() {
        let d = std::env::temp_dir().join(format!("skald_hitch_{}", std::process::id()));
        assert_eq!(next(&d), 1);
        for n in ["0002-klamm", "0010-my-scene", "notes"] {
            std::fs::create_dir_all(d.join(n)).unwrap();
        }
        assert_eq!(folders(&d).iter().map(|f| f.0).collect::<Vec<_>>(), [2, 10]);
        assert_eq!(next(&d), 11);
        std::fs::remove_dir_all(&d).unwrap();
    }
}

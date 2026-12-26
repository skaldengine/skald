use super::examples::ONLINE;
use crate::packages::One;
use anyhow::{Context, Result};
use skald_start::{Kind, NewGame, progress};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    thread::{Builder, JoinHandle},
};

pub type Load = fn(&Path, bool, &dyn Fn(&str)) -> Result<Vec<One>>;
pub static LOAD: OnceLock<Load> = OnceLock::new();

pub struct Made {
    pub dir: PathBuf,
    pub lacks: Option<String>,
    pub asks: Vec<One>,
}
pub struct Run {
    from: usize,
    all: usize,
    pub title: String,
    said: Arc<Mutex<String>>,
    job: JoinHandle<Result<Made>>,
}
impl Run {
    pub fn create(at: PathBuf, name: String, kind: &'static Kind) -> std::io::Result<Self> {
        Self::start(name.clone(), progress::steps(kind), move |say| {
            folder(&at)?;
            let new = NewGame::at(&at, &name)?;
            new.create(kind)?;
            Ok(loaded(new.dir, LOAD.get(), false, say))
        })
    }
    pub fn example(at: PathBuf, name: String, example: String) -> std::io::Result<Self> {
        Self::start(name.clone(), 0, move |say| {
            let online = ONLINE.get().context("this Skald cannot load examples")?;
            folder(&at)?;
            let dir = (online.fetch)(&at, &name, &example, say)?;
            Ok(loaded(dir, LOAD.get(), false, say))
        })
    }
    pub fn load(dir: PathBuf, title: String, yes: bool) -> std::io::Result<Self> {
        Self::start(title, 0, move |say| Ok(loaded(dir, LOAD.get(), yes, say)))
    }
    fn start(
        title: String,
        all: usize,
        work: impl FnOnce(&dyn Fn(&str)) -> Result<Made> + Send + 'static,
    ) -> std::io::Result<Self> {
        let said = Arc::new(Mutex::new(String::new()));
        let (from, says) = (progress::written(), said.clone());
        let say = move |text: &str| *says.lock().unwrap_or_else(|e| e.into_inner()) = text.into();
        let job = Builder::new().name("new project".into()).stack_size(8 << 20).spawn(move || work(&say))?;
        Ok(Self { from, all, title, said, job })
    }
    pub fn said(&self) -> String {
        self.said.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    pub fn part(&self) -> f32 {
        let part = (progress::written() - self.from) as f32 / self.all.max(1) as f32;
        part.clamp(0.02, 1.0)
    }
    pub fn is_finished(&self) -> bool {
        self.job.is_finished()
    }
    pub fn end(self) -> Result<Made, String> {
        match self.job.join() {
            Ok(made) => made.map_err(|e| format!("The project could not be created: {e:#}")),
            Err(_) => Err("The project could not be created, the reason is in the console".into()),
        }
    }
}
fn folder(at: &Path) -> Result<()> {
    std::fs::create_dir_all(at)
        .with_context(|| format!("the folder {} cannot be created. Choose one you may write into", at.display()))
}
fn loaded(dir: PathBuf, load: Option<&Load>, yes: bool, say: &dyn Fn(&str)) -> Made {
    match load.map_or(Ok(vec![]), |load| load(&dir, yes, say)) {
        Ok(asks) => Made { dir, lacks: None, asks },
        Err(e) => Made { dir, lacks: Some(format!("{e:#}")), asks: vec![] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_without_its_packages_is_there_and_says_what_it_lacks() {
        let dir = || PathBuf::from("somewhere/mill");
        let fails: Load = |dir, _, say| {
            say("Loading what it needs: platformer …");
            anyhow::bail!("{} lacks platformer", dir.file_name().unwrap().display())
        };
        let run = Run::start("mill".into(), 0, move |say| Ok(loaded(dir(), Some(&fails), false, say))).unwrap();
        while !run.is_finished() {
            std::thread::yield_now();
        }
        assert_eq!(run.said(), "Loading what it needs: platformer …");
        let made = run.end().unwrap();
        assert_eq!((made.dir, made.lacks.as_deref()), (dir(), Some("mill lacks platformer")));
        assert!(loaded(dir(), None, false, &|_| {}).lacks.is_none());
        let asks: Load =
            |_, yes, _| Ok(if yes { vec![] } else { vec![One { name: "lamps".into(), ..One::default() }] });
        let [first, sure] = [false, true].map(|yes| loaded(dir(), Some(&asks), yes, &|_| {}));
        assert_eq!((first.lacks, first.asks.len()), (None, 1));
        assert_eq!((sure.lacks, sure.asks.len()), (None, 0));
    }
}

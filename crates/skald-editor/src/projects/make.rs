use anyhow::{Context, Result};
use skald_start::{Kind, NewGame, progress};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    thread::{Builder, JoinHandle},
};

pub type Load = fn(&Path, &dyn Fn(&str)) -> Result<()>;
pub static LOAD: OnceLock<Load> = OnceLock::new();

pub struct Made {
    pub dir: PathBuf,
    pub lacks: Option<String>,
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
            std::fs::create_dir_all(&at).with_context(|| {
                format!("the folder {} cannot be created. Choose one you may write into", at.display())
            })?;
            let new = NewGame::at(&at, &name)?;
            new.create(kind)?;
            Ok(loaded(new.dir, LOAD.get(), say))
        })
    }
    pub fn load(dir: PathBuf, title: String) -> std::io::Result<Self> {
        Self::start(title, 0, move |say| Ok(loaded(dir, LOAD.get(), say)))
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
fn loaded(dir: PathBuf, load: Option<&Load>, say: &dyn Fn(&str)) -> Made {
    let lacks = load.and_then(|load| load(&dir, say).err()).map(|e| format!("{e:#}"));
    Made { dir, lacks }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_without_its_packages_is_there_and_says_what_it_lacks() {
        let dir = || PathBuf::from("somewhere/mill");
        let fails: Load = |dir, say| {
            say("Loading what it needs: platformer …");
            anyhow::bail!("{} lacks platformer", dir.file_name().unwrap().display())
        };
        let run = Run::start("mill".into(), 0, move |say| Ok(loaded(dir(), Some(&fails), say))).unwrap();
        while !run.is_finished() {
            std::thread::yield_now();
        }
        assert_eq!(run.said(), "Loading what it needs: platformer …");
        let made = run.end().unwrap();
        assert_eq!((made.dir, made.lacks.as_deref()), (dir(), Some("mill lacks platformer")));
        assert!(loaded(dir(), None, &|_| {}).lacks.is_none());
        let good: Load = |_, _| Ok(());
        assert!(loaded(dir(), Some(&good), &|_| {}).lacks.is_none());
    }
}

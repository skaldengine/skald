mod acts;
mod apply;
mod cook;
mod files;
mod headless;
mod hold;
mod install;
mod link;
mod lock;
mod photos;
mod quick;
mod reload;
mod server;
mod took;
mod world;

pub use acts::{running, seen};
pub use headless::headless;
pub use link::{Line, ask, begin, edits, ensure, runs};
pub use lock::By;
pub use server::Request;

use crate::{
    commands,
    engine::{Eye, Img},
    see::space::Shelf,
    session::Session,
};
use anyhow::{Context, Result};
use cook::Kitchen;
use files::{Files, Kind};
use serde_json::Value;
use skald_core::files::Workspace;
use skald_edit::Project;
use skald_render::MaterialDesc;
use skald_work::Steps;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

const LAST_WORDS: Duration = Duration::from_millis(500);

pub struct Dev {
    pub root: Workspace,
    pub dir: PathBuf,
    pub eye: Eye,
    pub mats: Vec<(String, MaterialDesc)>,
    pub last: Option<Value>,
    pub quit: bool,
    pub light: bool,
    pub still: bool,
    pub changed: Vec<PathBuf>,
    pub remade: bool,
    pub heard: bool,
    pub shelf: Shelf,
    id: u64,
    files: Files,
    kitchen: Kitchen,
    requests: Receiver<Request>,
    open: server::Open,
    held: Vec<Request>,
    owed: BTreeSet<String>,
    behind: bool,
    hold: Option<hold::Hold>,
    waited: Option<f32>,
    stale: Option<String>,
    saved: Vec<String>,
    slow: Option<usize>,
    game: String,
    project: Option<Project>,
    steps: Steps,
    keeps: bool,
    anew: Option<String>,
    former: Option<photos::Before>,
    photo: Option<photos::Photo>,
}

impl Dev {
    pub fn start(root: &Workspace, game: &str, by: By) -> Result<Self> {
        if let Some(why) = lock::taken(root) {
            anyhow::bail!("{why}");
        }
        let dir = root.join("cache/dev");
        std::fs::create_dir_all(&dir).with_context(|| {
            format!(
                "{} cannot be created. Skald keeps what it makes in the folder of the project: move the project to a \
                 place you may write to",
                dir.display()
            )
        })?;
        let files = Files::watch(root, game)?;
        let (requests, open) = server::serve(root, game, by)?;
        Ok(Self {
            root: root.clone(),
            dir,
            eye: Eye::default(),
            mats: vec![],
            last: None,
            quit: false,
            light: false,
            still: false,
            changed: vec![],
            remade: false,
            heard: false,
            shelf: Shelf::default(),
            id: 0,
            files,
            kitchen: Kitchen::new(),
            requests,
            open,
            held: vec![],
            owed: BTreeSet::new(),
            behind: false,
            hold: None,
            waited: None,
            stale: None,
            saved: vec![],
            slow: None,
            game: game.into(),
            project: None,
            steps: Steps::new(),
            keeps: false,
            anew: None,
            former: None,
            photo: None,
        })
    }
    pub fn hold_materials(&mut self, late: Duration) {
        self.files.late = late;
    }
    pub fn touched(&mut self) -> bool {
        self.files.touched()
    }
    pub fn waits(&self) -> bool {
        let works = !self.files.is_idle() || !self.kitchen.is_idle() || self.hold.is_some();
        works || self.held.iter().any(|r| self.comes_later(r))
    }
    pub fn is_settled(&self) -> bool {
        self.files.is_idle()
    }
    pub fn within<'a>(&self, p: &'a Path) -> Option<&'a Path> {
        self.files.within(p)
    }
    pub fn is_art(&self, p: &Path) -> bool {
        matches!(self.files.kind(p), Some(Kind::Art(_) | Kind::Fabrics))
    }
    pub fn is_shader(&self, p: &Path) -> bool {
        self.files.kind(p) == Some(Kind::Shader)
    }

    pub fn pump(&mut self, s: &mut Session) -> Result<bool> {
        if self.mats.is_empty() {
            self.mats = s.e.a.materials()?;
        }
        self.reload(s)?;
        if !self.light {
            for r in self.asked() {
                let t = Instant::now();
                let answer = self.act(Some(s), &r);
                r.answer(answer, t);
            }
        }
        for r in self.others() {
            if self.comes_later(&r) {
                self.held.push(r);
                continue;
            }
            self.heard = true;
            let t = Instant::now();
            let answer = commands::run(self, s, &r.cmd, &r.args);
            if self.comes_later(&r) {
                self.held.push(r);
                continue;
            }
            r.answer(answer.map(|v| self.marked(v)), t);
        }
        Ok(self.quit)
    }

    pub fn picture(&mut self, s: &mut Session, frames: u32, ui: bool) -> Result<Img> {
        let mut keep = std::mem::take(&mut s.e.game.world.borrow_mut().ui.items);
        keep.truncate(s.game_ui(keep.len()));
        if ui {
            s.e.game.world.borrow_mut().ui.items.clone_from(&keep);
        }
        let i = s.e.settle(&self.eye, frames, true);
        s.e.game.world.borrow_mut().ui.items = keep;
        i
    }
}
impl Drop for Dev {
    fn drop(&mut self) {
        std::fs::remove_file(link::info(&self.root)).ok();
        self.held.clear();
        self.requests.try_iter().for_each(drop);
        self.open.all_told(LAST_WORDS);
    }
}

use crate::dev::{self, Line};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use skald_core::files::Workspace;

pub trait Side {
    fn begin(&mut self, wishes: &Value) -> Result<()>;
    fn ask(&mut self, command: &str, args: Map<String, Value>) -> Result<Value>;
    fn is_there(&self) -> bool;
    fn is_own(&self) -> bool;
}

pub struct Live {
    root: Workspace,
    game: String,
    line: Option<Line>,
    own: bool,
}
impl Live {
    pub fn new(root: &Workspace, game: &str) -> Self {
        Self { root: root.clone(), game: game.into(), line: None, own: false }
    }
}
impl Side for Live {
    fn begin(&mut self, wishes: &Value) -> Result<()> {
        self.line = Line::open(&self.root);
        if self.line.is_none() {
            let how: Vec<&str> = wishes["scene"].as_str().map_or(vec![], |s| vec!["--scene", s]);
            dev::begin(&self.root, &self.game, &how)?;
            self.line = Line::open(&self.root);
            self.own = true;
        }
        self.line.as_ref().map(|_| ()).context("The game did not start")
    }
    fn ask(&mut self, command: &str, args: Map<String, Value>) -> Result<Value> {
        let line = self.line.as_mut().context("The game does not run")?;
        if let Ok(answer) = line.ask(command, &args) {
            return answer;
        }
        self.line = Line::open(&self.root);
        let line = self.line.as_mut().context("The game has ended")?;
        line.ask(command, &args).inspect_err(|_| self.line = None)?
    }
    fn is_there(&self) -> bool {
        self.line.is_some()
    }
    fn is_own(&self) -> bool {
        self.own
    }
}

#[path = "../support/mod.rs"]
mod support;

mod built;
mod drive;
mod ears;
mod faults;
mod keep;
mod life;
mod objects;
mod old;
mod reload;
mod scene;
mod told;

use skald_core::{assets::Assets, script::Game};
use support::{game, run};

pub struct Play {
    pub a: Assets,
    pub g: Game,
}
impl Play {
    pub fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let base = [("scenes/s.toml", ""), ("scripts/s.luau", ""), ("scenes/t.toml", ""), ("scripts/t.luau", "")];
        let all: Vec<_> = base.iter().chain(files).copied().collect();
        Self::begin(name, game(&format!("components_{name}"), &all))
    }
    pub fn begin(name: &str, a: Assets) -> Self {
        let g = Game::new(&a, "s", Default::default()).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        Self { a, g }
    }
    pub fn steps(&mut self, n: usize) {
        run(&mut self.g, &self.a, n);
    }
    pub fn eval(&mut self, code: &str) -> String {
        self.g.eval(code).unwrap_or_else(|e| panic!("{code}\n{e:#}"))
    }
    pub fn error(&mut self, code: &str) -> String {
        match self.g.eval(code) {
            Ok(v) => panic!("{code}\nworked and gave {v}"),
            Err(e) => format!("{e:#}"),
        }
    }
    pub fn save(&mut self) -> serde_json::Map<String, serde_json::Value> {
        self.eval("emit('saving')");
        self.g.script.settle().unwrap();
        self.g.world.borrow_mut().kept(true)
    }
    pub fn said(&mut self) -> Vec<String> {
        std::mem::take(&mut self.g.world.borrow_mut().log)
    }
    pub fn faults(&self) -> Vec<String> {
        self.g.script.faults()
    }
    pub fn fine(&self) {
        assert_eq!(self.faults(), Vec::<String>::new());
    }
    pub fn write(&self, file: &str, text: &str) {
        let at = self.a.game.join(file);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
}
pub fn list(text: &str) -> Vec<String> {
    text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

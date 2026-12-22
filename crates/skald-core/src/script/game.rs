//! Ein laufendes Spiel: Welt, Skript und Aufzeichnung, Bild für Bild.
use super::{Script, access::Shared};
use crate::{
    assets::Assets,
    input::{Input, Replay},
    scene::SceneDesc,
    world::World,
};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use std::{cell::RefCell, rc::Rc};

/// Letzter Szenenwechsel. Von dort beginnt ein Neuaufbau.
pub(super) struct Mark {
    pub frame: usize,
    pub scene: String,
    pub store: Map<String, Value>,
}
pub struct Game {
    pub world: Shared,
    pub script: Script,
    pub replay: Replay,
    pub bot: Option<String>,
    pub(super) mark: Mark,
}
impl Game {
    pub fn new(a: &Assets, scene: &str, store: Map<String, Value>) -> Result<Self> {
        Self::start(a, Replay { seed: 7, scene: scene.into(), store, ..Default::default() })
    }
    /// Beginnen, wie es die Aufzeichnung vorgibt. Ihre Bilder kommen aus `run`.
    pub(super) fn start(a: &Assets, r: Replay) -> Result<Self> {
        let (world, script) = load(a, &r.scene, r.store.clone(), r.seed)?;
        let mark = Mark { frame: 0, scene: r.scene.clone(), store: r.store.clone() };
        Ok(Self { world, script, mark, replay: r, bot: None })
    }
    /// Testspieler übernehmen lassen, `None` beendet ihn.
    pub fn set_bot(&mut self, a: &Assets, name: Option<&str>) -> Result<()> {
        self.script.set_bot(a, name)?;
        self.bot = name.map(String::from);
        Ok(())
    }
    /// Luau ausführen und fürs Nachspielen merken.
    pub fn eval(&mut self, code: &str) -> Result<String> {
        let r = self.script.eval(code)?;
        self.replay.evals.push((self.replay.frames.len(), code.into()));
        Ok(r)
    }
    /// Ein Bild weiter. `out` ist die Bildgröße für die Oberfläche.
    pub fn tick(&mut self, a: &Assets, input: Input, out: [u32; 2]) -> Result<()> {
        let input = self.script.bot_input(input.dt)?.unwrap_or(input);
        self.replay.frames.push(input);
        {
            let mut w = self.world.borrow_mut();
            w.begin(input);
            w.ui.begin(out);
        }
        self.script.tick(&self.world)?;
        self.world.borrow_mut().step();
        self.script.after(&self.world)?;
        let next = self.world.borrow_mut().goto.take();
        next.map_or(Ok(()), |scene| self.enter(a, scene))
    }
    /// Szene wechseln, der Spielstand kommt mit.
    fn enter(&mut self, a: &Assets, scene: String) -> Result<()> {
        let store = std::mem::take(&mut self.world.borrow_mut().store);
        (self.world, self.script) =
            load(a, &scene, store.clone(), self.replay.seed).with_context(|| format!("scene '{scene}'"))?;
        self.mark = Mark { frame: self.replay.frames.len(), scene, store };
        self.world.borrow_mut().store_dirty = true;
        self.script.set_bot(a, self.bot.as_deref())
    }
}
fn load(a: &Assets, scene: &str, store: Map<String, Value>, seed: u64) -> Result<(Shared, Script)> {
    let d = SceneDesc::load(a, scene)?;
    let file = d.script.clone().unwrap_or_else(|| format!("scripts/{scene}.luau"));
    let mut w = World::new(a, scene, d, seed)?;
    w.store = store;
    let w = Rc::new(RefCell::new(w));
    let s = Script::new(a, &w, &file)?;
    Ok((w, s))
}

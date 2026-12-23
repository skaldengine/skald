//! Ein laufendes Spiel: Welt, Skript und Aufzeichnung, Bild für Bild.
use super::{Script, access::Shared, code};
use crate::{
    assets::{Assets, Needs},
    input::{Input, Replay},
    scene::SceneDesc,
    settings::Saved,
    world::{Goto, World},
};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use skald_render::WaterSet;
use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, OnceLock},
    thread::JoinHandle,
};

/// Zufall eines neuen Spiels
const SEED: u64 = 7;

/// Letzter Szenenwechsel. Von dort beginnt ein Neuaufbau.
pub(super) struct Mark {
    pub frame: usize,
    pub scene: String,
    pub store: Map<String, Value>,
    pub settings: Saved,
}
pub struct Game {
    pub world: Shared,
    pub script: Script,
    pub replay: Replay,
    pub bot: Option<String>,
    pub(super) mark: Mark,
    next: Option<Next>,
}
/// Die nächste Welt, die neben dem Spiel entsteht
struct Next {
    scene: String,
    ahead: Arc<Ahead>,
    job: JoinHandle<Result<World>>,
}
/// Was die Karte schon vor dem Wechsel haben sollte
#[derive(Default)]
struct Ahead {
    /// Steht fest, lange bevor die Welt fertig ist
    need: OnceLock<Needs>,
    water: OnceLock<Arc<WaterSet>>,
}
impl Next {
    fn begin(a: &Assets, scene: String, seed: u64) -> Result<Self> {
        a.text(&format!("scenes/{scene}.toml")).with_context(|| format!("world:prepare(\"{scene}\")"))?;
        let (a, s) = (a.clone(), scene.clone());
        let ahead = Arc::new(Ahead::default());
        let told = ahead.clone();
        let job = std::thread::Builder::new().name("next scene".into()).stack_size(8 << 20);
        let work = move || {
            let _ = told.need.set(a.needs(Some(&s))?);
            let w = build(&a, &s, seed)?;
            let _ = told.water.set(w.water.clone());
            code::warm(&a.game);
            Ok(w)
        };
        Ok(Self { scene, ahead, job: job.spawn(work)? })
    }
}
impl Game {
    pub fn new(a: &Assets, scene: &str, store: Map<String, Value>) -> Result<Self> {
        Self::start(a, Replay { scene: scene.into(), store, ..fresh(a) })
    }
    /// Die Welt einer Szene, noch ohne Skript. Geht auf jedem Thread
    pub fn world(a: &Assets, scene: &str) -> Result<World> {
        build(a, scene, SEED)
    }
    /// Mit einer Welt aus [`Self::world`] beginnen
    pub fn with(a: &Assets, w: World, store: Map<String, Value>) -> Result<Self> {
        Self::seeded(a, w, store, SEED)
    }
    fn seeded(a: &Assets, mut w: World, store: Map<String, Value>, seed: u64) -> Result<Self> {
        let scene = w.scene_name.clone();
        w.store = store.clone();
        let (world, script) = run(a, w)?;
        let replay = Replay { seed, scene: scene.clone(), store: store.clone(), ..fresh(a) };
        let mark = Mark { frame: 0, scene, store, settings: replay.settings.clone() };
        Ok(Self { world, script, mark, replay, bot: None, next: None })
    }
    /// Eine Szene mit einem mitgelieferten Baustein statt ihres Skripts und eigenem Zufall, für `skald balance`
    pub fn drill(a: &Assets, scene: &str, module: &str, store: Map<String, Value>, seed: u64) -> Result<Self> {
        let mut w = build(a, scene, seed)?;
        w.scene.script = Some(module.into());
        Self::seeded(a, w, store, seed)
    }
    /// Eine Welt aus [`Self::world`] ohne ihr Skript: Es geschieht nichts von selbst. Für den Editor
    pub fn still(a: &Assets, w: World) -> Result<Self> {
        let scene = w.scene_name.clone();
        let world = Rc::new(RefCell::new(w));
        let script = Script::silent(a, &world)?;
        let replay = Replay { seed: SEED, scene: scene.clone(), ..Default::default() };
        let mark = Mark { frame: 0, scene, store: Map::new(), settings: Default::default() };
        Ok(Self { world, script, mark, replay, bot: None, next: None })
    }
    /// Beginnen, wie es die Aufzeichnung vorgibt. Ihre Bilder kommen aus `run`.
    pub(super) fn start(a: &Assets, r: Replay) -> Result<Self> {
        let (world, script) = load(a, &r)?;
        let mark = Mark { frame: 0, scene: r.scene.clone(), store: r.store.clone(), settings: r.settings.clone() };
        Ok(Self { world, script, mark, replay: r, bot: None, next: None })
    }
    /// Eine Aufzeichnung, die beim letzten Szenenwechsel beginnt, noch ohne Bilder, und das Bild, ab dem sie gilt
    pub fn recording(&self) -> (Replay, usize) {
        let m = &self.mark;
        let evals = self.replay.evals.iter().filter(|e| e.0 >= m.frame).map(|e| (e.0 - m.frame, e.1.clone())).collect();
        let r = Replay {
            seed: self.replay.seed,
            scene: m.scene.clone(),
            store: m.store.clone(),
            settings: m.settings.clone(),
            actions: self.replay.actions.clone(),
            evals,
            frames: vec![],
        };
        (r, m.frame)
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
        let input = self.script.bot_input(input.dt, &self.replay.actions)?.unwrap_or(input);
        self.replay.frames.push(input);
        {
            let mut w = self.world.borrow_mut();
            w.begin(input);
            w.ui.begin(out);
        }
        self.script.tick(&self.world)?;
        self.world.borrow_mut().step();
        let jump = self.world.borrow().cut;
        self.world.borrow_mut().tend_zones(a, jump)?;
        self.script.after(&self.world)?;
        let (next, goto) = {
            let mut w = self.world.borrow_mut();
            (w.prepare.take(), w.goto.take())
        };
        if let Some(scene) = next.filter(|s| self.preparing() != Some(s)) {
            self.next = Some(Next::begin(a, scene, self.replay.seed)?);
        }
        goto.map_or(Ok(()), |g| self.enter(a, g))
    }
    /// Szene, die das Skript mit `world:prepare` angekündigt hat
    pub fn preparing(&self) -> Option<&str> {
        self.next.as_ref().map(|n| &n.scene[..])
    }
    /// Was die angekündigte Szene auf der Karte braucht, sobald es feststeht
    pub fn upcoming(&self) -> Option<&Needs> {
        self.next.as_ref()?.ahead.need.get()
    }
    /// Gewässer, die gleich gelten: die der angekündigten Szene oder die einer neuen Zone
    pub fn water_ahead(&self) -> Option<Arc<WaterSet>> {
        let next = self.next.as_ref().and_then(|n| n.ahead.water.get().cloned());
        next.or_else(|| self.world.borrow().water_ahead().cloned())
    }
    /// Szene wechseln, der Spielstand kommt mit.
    fn enter(&mut self, a: &Assets, g: Goto) -> Result<()> {
        let ready = self.next.take().filter(|n| n.scene == g.scene);
        let mut w = match ready {
            Some(n) => n.job.join().unwrap_or_else(|_| anyhow::bail!("preparing the scene crashed")),
            None => build(a, &g.scene, self.replay.seed),
        }
        .with_context(|| format!("scene '{}'", g.scene))?;
        let store = g.store.unwrap_or_else(|| {
            let mut old = self.world.borrow_mut();
            old.leave();
            std::mem::take(&mut old.store)
        });
        w.store = store.clone();
        w.store_dirty = true;
        w.desk.carry(&self.world.borrow().desk);
        match &g.seam {
            // Von hier aus ließe sich nichts nachspielen, das Mitgebrachte fehlte. Es gilt weiter der letzte Schnitt
            Some(s) => w.take_over(&mut self.world.borrow_mut(), s)?,
            None => {
                let settings = w.desk.settings.saved.clone();
                self.mark = Mark { frame: self.replay.frames.len(), scene: g.scene.clone(), store, settings }
            }
        }
        let new = run(a, w).with_context(|| format!("scene '{}'", g.scene))?;
        let old = std::mem::replace(&mut self.world, new.0);
        self.script = new.1;
        discard(old);
        self.script.set_bot(a, self.bot.as_deref())
    }
}
/// Eine große Welt abzuräumen dauert länger als ein Bild, das macht ein anderer Thread
fn discard(w: Shared) {
    if let Ok(w) = Rc::try_unwrap(w).map(RefCell::into_inner) {
        let _ = std::thread::Builder::new().name("old scene".into()).spawn(move || drop(w));
    }
}
/// Aufzeichnung eines Spiels, das jetzt beginnt
fn fresh(a: &Assets) -> Replay {
    let s = &a.desk.settings;
    Replay { seed: SEED, settings: s.saved.clone(), actions: s.actions.clone(), ..Default::default() }
}
fn load(a: &Assets, r: &Replay) -> Result<(Shared, Script)> {
    let mut w = build(a, &r.scene, r.seed)?;
    w.store = r.store.clone();
    w.desk.settings.saved = r.settings.clone();
    run(a, w)
}
fn build(a: &Assets, scene: &str, seed: u64) -> Result<World> {
    World::new(a, scene, SceneDesc::load(a, scene)?, seed)
}
/// Das Skript der Szene beginnen
fn run(a: &Assets, w: World) -> Result<(Shared, Script)> {
    let file = w.scene.script.clone().unwrap_or_else(|| format!("scripts/{}.luau", w.scene_name));
    let mut w = w;
    w.speak(None)?;
    w.restore()?;
    let w = Rc::new(RefCell::new(w));
    let s = Script::new(a, &w, &file);
    code::forget();
    let s = s?;
    // `start()` darf die Kamera anderswohin gesetzt haben
    w.borrow_mut().tend_zones(a, true)?;
    Ok((w, s))
}

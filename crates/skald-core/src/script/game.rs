//! Ein laufendes Spiel: Welt, Skript und Aufzeichnung, Bild für Bild.
use super::{Script, SharedNet, access::Shared, code, next::Next, roll::Rolled};
use crate::{
    assets::Assets,
    input::{Input, Replay},
    net::{Lasting, Net, Rules},
    settings::Saved,
    world::{Goto, World},
};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use skald_work::part;
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// Zufall eines neuen Spiels
pub(super) const SEED: u64 = 7;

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
    pub(super) next: Option<Next>,
    /// Nur mit einer `net.toml`
    pub net: Option<SharedNet>,
    /// Nur im Modell `rollback`: was es zum Zurückspulen braucht
    pub(super) rolled: Box<Rolled>,
    /// So oft wechselte die Szene, auch in dieselbe von vorn: Am Namen allein sieht das niemand
    pub changes: u32,
}
impl Game {
    pub fn new(a: &Assets, scene: &str, store: Map<String, Value>) -> Result<Self> {
        Self::start(a, Replay { scene: scene.into(), store, ..fresh(a) })
    }
    /// Wie [`Self::new`], aber mit anderem Zufall
    pub fn seeded(a: &Assets, scene: &str, store: Map<String, Value>, seed: u64) -> Result<Self> {
        Self::start(a, Replay { seed, scene: scene.into(), store, ..fresh(a) })
    }
    /// Die Welt einer Szene, noch ohne Skript. Geht auf jedem Thread
    pub fn world(a: &Assets, scene: &str) -> Result<World> {
        build(a, scene, SEED)
    }
    /// Mit einer Welt aus [`Self::world`] beginnen
    pub fn with(a: &Assets, w: World, store: Map<String, Value>) -> Result<Self> {
        Self::begin(a, w, store, SEED)
    }
    fn begin(a: &Assets, mut w: World, store: Map<String, Value>, seed: u64) -> Result<Self> {
        let scene = w.scene_name.clone();
        w.store = store.clone();
        Ok(Self::running(a, run(a, w, None, None)?, scene, store, seed))
    }
    pub(super) fn running(a: &Assets, r: Running, scene: String, store: Map<String, Value>, seed: u64) -> Self {
        let (world, script, net) = r;
        net.iter().for_each(|n| n.borrow_mut().set_seed(seed));
        let replay = Replay { seed, scene: scene.clone(), store: store.clone(), ..fresh(a) };
        let mark = Mark { frame: 0, scene, store, settings: replay.settings.clone() };
        Self { world, script, mark, replay, bot: None, next: None, net, rolled: Default::default(), changes: 0 }
    }
    /// Eine Szene mit einem mitgelieferten Baustein statt ihres Skripts und eigenem Zufall, für `skald balance`
    pub fn drill(a: &Assets, scene: &str, module: &str, store: Map<String, Value>, seed: u64) -> Result<Self> {
        let mut w = build(a, scene, seed)?;
        w.scene.script = Some(module.into());
        Self::begin(a, w, store, seed)
    }
    /// Eine Welt aus [`Self::world`] ohne ihr Skript: Es geschieht nichts von selbst. Für den Editor
    pub fn still(a: &Assets, w: World) -> Result<Self> {
        let scene = w.scene_name.clone();
        let world = Rc::new(RefCell::new(w));
        let script = Script::silent(a, &world)?;
        let replay = Replay { seed: SEED, scene: scene.clone(), ..Default::default() };
        let mark = Mark { frame: 0, scene, store: Map::new(), settings: Default::default() };
        let rolled = Default::default();
        Ok(Self { world, script, mark, replay, bot: None, next: None, net: None, rolled, changes: 0 })
    }
    /// Beginnen, wie es die Aufzeichnung vorgibt. Ihre Bilder kommen aus `run`.
    pub(super) fn start(a: &Assets, r: Replay) -> Result<Self> {
        let (world, script, net) = load(a, &r)?;
        let mark = Mark { frame: 0, scene: r.scene.clone(), store: r.store.clone(), settings: r.settings.clone() };
        net.iter().for_each(|n| n.borrow_mut().set_seed(r.seed));
        let rolled = Default::default();
        Ok(Self { world, script, mark, replay: r, bot: None, next: None, net, rolled, changes: 0 })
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
        let cells = input.cells.clone();
        let mut input = self.script.bot_input(input.dt, &self.replay.actions)?.unwrap_or(input);
        // Was die Karte geantwortet hat, erfährt das Spiel auch, wenn ein Bot spielt
        input.cells = cells;
        self.replay.frames.push(input.clone());
        if self.net.as_ref().is_some_and(|n| n.borrow().awake && n.borrow().rules.roll()) {
            return self.roll(a, input, out);
        }
        {
            part!("begin");
            let mut w = self.world.borrow_mut();
            w.begin(input);
            w.ui.begin(out);
            w.pane_lines();
        }
        let net = self.net.clone().filter(|n| self.awake(n));
        {
            part!("script");
            if let Some(n) = &net {
                self.script.net_begin(n, &self.world)?;
            }
            self.script.tick(&self.world)?;
            if let Some(n) = &net {
                self.script.net_end(n)?;
            }
        }
        self.world.borrow_mut().step();
        {
            part!("zones");
            if let Some(n) = &net {
                n.borrow().surround(&mut self.world.borrow_mut());
            }
            let jump = self.world.borrow().cut;
            self.world.borrow_mut().tend_zones(a, jump)?;
        }
        {
            part!("events and draw()");
            self.script.after(&self.world)?;
        }
        if let Some(n) = &net {
            part!("network");
            n.borrow_mut().after(&mut self.world.borrow_mut());
            self.keep_world(n)?;
            if let Some(g) = self.follow(a)? {
                return self.enter(a, g);
            }
        }
        let (next, goto) = {
            let mut w = self.world.borrow_mut();
            (w.prepare.take(), w.goto.take())
        };
        if let Some(scene) = next {
            self.prepare(a, &scene, self.replay.seed)?;
        }
        goto.map_or(Ok(()), |g| self.enter(a, g))
    }
    /// Ein Skript ohne `skald/net` merkt nichts davon, dass es eine `net.toml` gibt
    fn awake(&self, n: &SharedNet) -> bool {
        let on = n.borrow().awake;
        if !on {
            self.world.borrow_mut().others.sleep();
        }
        on
    }
    /// Als Mitspieler: Die Szene des Servers entsteht nebenher, hier geht es so lange weiter
    fn follow(&mut self, a: &Assets) -> Result<Option<Goto>> {
        let Some(n) = &self.net else { return Ok(None) };
        let n = n.borrow();
        if !n.leads() {
            // Wohin es geht, sagt nur der Server
            let mut w = self.world.borrow_mut();
            if let Some(g) = w.goto.take() {
                log::warn!("net: only the server changes the scene, world:load(\"{}\") is ignored", g.scene);
            }
            w.prepare = None;
        }
        let Some(scene) = n.wanted() else { return Ok(None) };
        let (scene, now) = (scene.to_string(), n.is_simulated());
        drop(n);
        self.prepare(a, &scene, self.replay.seed)?;
        Ok((now || self.is_prepared()).then_some(Goto { scene, seam: None, store: None }))
    }
    /// Szene wechseln, der Spielstand kommt mit.
    pub(super) fn enter(&mut self, a: &Assets, g: Goto) -> Result<()> {
        let ready = self.next.take().filter(|n| n.scene == g.scene);
        let mut w = match ready {
            Some(n) => n.job.join().unwrap_or_else(|_| anyhow::bail!("preparing the scene crashed")),
            None => build(a, &g.scene, self.replay.seed),
        }
        .with_context(|| format!("scene '{}'", g.scene))?;
        let loaded = g.store.is_some();
        self.net.iter().for_each(|n| self.script.net_remember(n));
        let store = match g.store {
            Some(s) => s,
            None => {
                self.script.leaving()?;
                self.script.settle()?;
                let mut old = self.world.borrow_mut();
                old.leave();
                // Kopiert: Beginnt die neue Szene nicht, steht noch die alte da, und ihr Spielstand kommt auf die Platte
                old.store.clone()
            }
        };
        w.store = store.clone();
        w.store_dirty = true;
        w.desk.carry(&self.world.borrow().desk);
        if !loaded {
            w.memory.tunes = self.world.borrow().memory.tunes.passed(g.seam.is_some());
        }
        match &g.seam {
            // Von hier aus ließe sich nichts nachspielen, das Mitgebrachte fehlte. Es gilt weiter der letzte Schnitt
            Some(s) => w.take_over(&mut self.world.borrow_mut(), s)?,
            None => {
                w.hear_from(&mut self.world.borrow_mut(), loaded);
                let settings = w.desk.settings.saved.clone();
                self.mark = Mark { frame: self.replay.frames.len(), scene: g.scene.clone(), store, settings }
            }
        }
        self.net.iter().for_each(|n| n.borrow_mut().set_seed(self.replay.seed));
        self.rolled = Default::default();
        let (world, script, _) = run(a, w, self.net.clone(), None).with_context(|| format!("scene '{}'", g.scene))?;
        let old = std::mem::replace(&mut self.world, world);
        self.script = script;
        self.changes += 1;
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
fn load(a: &Assets, r: &Replay) -> Result<Running> {
    let mut w = build(a, &r.scene, r.seed)?;
    w.store = r.store.clone();
    w.desk.settings.saved = r.settings.clone();
    run(a, w, None, None)
}
pub(super) fn build(a: &Assets, scene: &str, seed: u64) -> Result<World> {
    World::new(a, scene, a.scene(scene)?, seed)
}
pub(super) type Running = (Shared, Script, Option<SharedNet>);
/// Das Skript der Szene beginnen. `net`: Verbindung aus der vorigen Szene, `l`: diese Welt bleibt
pub(super) fn run(a: &Assets, w: World, net: Option<SharedNet>, l: Option<Lasting>) -> Result<Running> {
    let file = w.scene.script.clone().unwrap_or_else(|| format!("scripts/{}.luau", w.scene_name));
    let mut w = w;
    w.speak(None)?;
    let net = match net {
        Some(n) => {
            n.borrow_mut().enter(&mut w);
            Some(n)
        }
        None => match Rules::load(a)? {
            Some(r) => {
                let mut n = Net::new(Arc::new(r), &a.game, &mut w);
                l.map_or(Ok(()), |l| n.adopt_world(l))?;
                Some(Rc::new(RefCell::new(n)))
            }
            None => None,
        },
    };
    // Erst jetzt: Was der Spielstand fortnimmt und hinstellt, erfahren auch die Mitspieler
    w.restore()?;
    let w = Rc::new(RefCell::new(w));
    let s = Script::new(a, &w, net.as_ref(), &file);
    code::forget();
    let s = s?;
    w.borrow_mut().resume_tunes();
    // `start()` darf die Kamera anderswohin gesetzt haben
    w.borrow_mut().tend_zones(a, true)?;
    s.wire()?;
    if net.is_some() {
        s.files.borrow_mut().push(a.game.join("net.toml"));
    }
    Ok((w, s, net))
}

pub(super) use super::boot::{Running, build, load, run};
use super::{Script, SharedNet, access::Shared, fault::Faults, next::Next, roll::Rolled};
use crate::{
    assets::{Assets, bring},
    files,
    input::{Input, Replay},
    save::settled,
    settings::Saved,
    world::{Goto, World},
};
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use skald_work::part;
use std::{cell::RefCell, rc::Rc, time::Duration};

pub(super) const SEED: u64 = 7;
const SPARE: Duration = Duration::from_millis(4);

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
    pub net: Option<SharedNet>,
    pub(super) rolled: Box<Rolled>,
    pub changes: u32,
}
impl Game {
    pub fn new(a: &Assets, scene: &str, store: Map<String, Value>) -> Result<Self> {
        Self::start(a, Replay { scene: scene.into(), store, ..fresh(a) })
    }
    pub fn seeded(a: &Assets, scene: &str, store: Map<String, Value>, seed: u64) -> Result<Self> {
        Self::start(a, Replay { seed, scene: scene.into(), store, ..fresh(a) })
    }
    pub fn world(a: &Assets, scene: &str) -> Result<World> {
        build(a, scene, &[], SEED)
    }
    pub fn with(a: &Assets, w: World, store: Map<String, Value>) -> Result<Self> {
        Self::begin(a, w, store, SEED)
    }
    fn begin(a: &Assets, mut w: World, store: Map<String, Value>, seed: u64) -> Result<Self> {
        let scene = w.scene_name.clone();
        w.store = settled(store.clone(), a.example_of(&scene));
        Ok(Self::running(a, run(a, w, None, None)?, scene, store, seed))
    }
    pub(super) fn running(a: &Assets, r: Running, scene: String, store: Map<String, Value>, seed: u64) -> Self {
        let (world, script, net) = r;
        net.iter().for_each(|n| n.borrow_mut().set_seed(seed));
        let actions = world.borrow().desk.settings.actions.clone();
        let replay = Replay { seed, scene: scene.clone(), store: store.clone(), actions, ..fresh(a) };
        let mark = Mark { frame: 0, scene, store, settings: replay.settings.clone() };
        Self { world, script, mark, replay, bot: None, next: None, net, rolled: Default::default(), changes: 0 }
    }
    pub fn drill(a: &Assets, scene: &str, module: &str, store: Map<String, Value>, seed: u64) -> Result<Self> {
        let mut w = build(a, scene, &[], seed)?;
        w.scene.script = Some(module.into());
        Self::begin(a, w, store, seed)
    }
    pub fn still(a: &Assets, w: World) -> Result<Self> {
        let scene = w.scene_name.clone();
        let world = Rc::new(RefCell::new(w));
        let script = Script::silent(a, &world)?;
        let replay = Replay { seed: SEED, scene: scene.clone(), ..Default::default() };
        let mark = Mark { frame: 0, scene, store: Map::new(), settings: Default::default() };
        let rolled = Default::default();
        Ok(Self { world, script, mark, replay, bot: None, next: None, net: None, rolled, changes: 0 })
    }
    pub(super) fn start(a: &Assets, mut r: Replay) -> Result<Self> {
        let (world, script, net) = load(a, &r)?;
        if world.borrow().desk.example {
            r.actions = world.borrow().desk.settings.actions.clone();
        }
        let mark = Mark { frame: 0, scene: r.scene.clone(), store: r.store.clone(), settings: r.settings.clone() };
        net.iter().for_each(|n| n.borrow_mut().set_seed(r.seed));
        let rolled = Default::default();
        Ok(Self { world, script, mark, replay: r, bot: None, next: None, net, rolled, changes: 0 })
    }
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
    pub fn set_bot(&mut self, a: &Assets, name: Option<&str>) -> Result<()> {
        self.script.set_bot(a, name)?;
        self.bot = name.map(String::from);
        Ok(())
    }
    pub fn eval(&mut self, code: &str) -> Result<String> {
        let r = self.script.eval(code)?;
        self.replay.evals.push((self.replay.frames.len(), code.into()));
        Ok(r)
    }
    pub fn tick(&mut self, a: &Assets, input: Input, out: [u32; 2]) -> Result<()> {
        self.open(a)?;
        if skald_work::alone() {
            part!("beside");
            skald_work::spare(SPARE);
        }
        let cells = input.cells.clone();
        let mut input = self.script.bot_input(input.dt, &self.replay.actions)?.unwrap_or(input);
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
            w.films.begin();
            let dt = w.input.dt;
            w.films.step(dt);
            w.pane_lines();
        }
        let net = self.net.clone().filter(|n| self.awake(n));
        let mut wrong = Faults::default();
        {
            part!("script");
            if let Some(n) = &net {
                wrong.note(self.script.net_begin(n, &self.world));
            }
            wrong.note(self.script.tick(&self.world));
            if let Some(n) = &net {
                wrong.note(self.script.net_end(n));
            }
        }
        self.world.borrow_mut().step();
        {
            part!("zones");
            if let Some(n) = &net {
                n.borrow().surround(&mut self.world.borrow_mut());
            }
            let jump = self.world.borrow().cut;
            wrong.note(self.world.borrow_mut().tend_zones(a, jump));
        }
        {
            part!("events and draw()");
            wrong.note(self.script.after(&self.world));
        }
        if let Some(n) = &net {
            part!("network");
            n.borrow_mut().after(&mut self.world.borrow_mut());
            wrong.note(self.keep_world(n));
            if let Some(g) = wrong.note(self.follow(a)).flatten() {
                wrong.note(self.enter(a, g));
                return wrong.end();
            }
        }
        let (next, goto) = {
            let mut w = self.world.borrow_mut();
            (w.prepare.take_if(|s| files::has_scene(&s.0)), w.goto.take_if(|g| files::has_scene(&g.scene)))
        };
        if let Some((scene, more)) = next {
            wrong.note(self.prepare(a, &scene, more, self.replay.seed));
        }
        if let Some(g) = goto {
            wrong.note(self.enter(a, g));
        }
        wrong.end()
    }
    pub fn lacks(&self) -> Option<String> {
        let w = self.world.borrow();
        let wanted = w.goto.as_ref().map(|g| &g.scene).or(w.prepare.as_ref().map(|s| &s.0));
        wanted.filter(|s| !files::has_scene(s)).cloned()
    }
    pub fn stands_still(&self) -> bool {
        self.world.borrow().goto.as_ref().is_some_and(|g| !files::has_scene(&g.scene))
    }
    fn open(&mut self, a: &Assets) -> Result<()> {
        if !self.script.is_closed() {
            return self.script.awake();
        }
        self.script.ready()?;
        self.world.borrow_mut().tend_zones(a, true)?;
        self.script.wire()
    }
    fn awake(&self, n: &SharedNet) -> bool {
        let on = n.borrow().awake;
        if !on {
            self.world.borrow_mut().others.sleep();
        }
        on
    }
    fn follow(&mut self, a: &Assets) -> Result<Option<Goto>> {
        let Some(n) = &self.net else { return Ok(None) };
        let n = n.borrow();
        if !n.leads() {
            let mut w = self.world.borrow_mut();
            if let Some(g) = w.goto.take() {
                log::warn!("net: only the server changes the scene, world:load(\"{}\") is ignored", g.scene);
            }
            w.prepare = None;
        }
        let Some((scene, more)) = n.wanted() else { return Ok(None) };
        let (scene, more, now) = (scene.to_string(), more.to_vec(), n.is_simulated());
        drop(n);
        self.prepare(a, &scene, more.clone(), self.replay.seed)?;
        let ready = now || self.is_prepared();
        Ok(ready.then_some(Goto { scene, seam: None, store: None, preload: Some(more) }))
    }
    pub(super) fn enter(&mut self, a: &Assets, g: Goto) -> Result<()> {
        part!("change of scene");
        let said = g.brings();
        let ready = self.next.take().filter(|n| n.scene == g.scene && said.as_ref().is_none_or(|m| *m == n.more));
        let more = said.or_else(|| ready.as_ref().map(|n| n.more.clone())).unwrap_or_default();
        let mut w = match ready {
            Some(n) => {
                let w = n.job.join().unwrap_or_else(|_| anyhow::bail!("preparing the scene crashed"));
                w.map(|w| *w)
            }
            None => build(a, &g.scene, &more, self.replay.seed),
        }
        .with_context(|| format!("scene '{}'", g.scene))?;
        let loaded = g.store.is_some();
        self.net.iter().for_each(|n| self.script.net_remember(n));
        let store = match g.store {
            Some(mut s) => {
                self.script.close()?;
                self.world.borrow().lend_home(&mut s);
                s
            }
            None => {
                self.script.leaving()?;
                self.script.settle()?;
                let mut old = self.world.borrow_mut();
                old.leave();
                old.store.clone()
            }
        };
        let mut store = settled(store, a.example_of(&g.scene));
        bring(&mut store, &more);
        w.store = store.clone();
        w.store_dirty = true;
        w.desk.carry(&self.world.borrow().desk);
        if w.desk.example {
            self.replay.actions = w.desk.settings.actions.clone();
        }
        if !loaded {
            w.memory.tunes = self.world.borrow().memory.tunes.passed(g.seam.is_some());
        }
        match &g.seam {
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
        script.wheel.swap(&self.script.wheel);
        self.script = script;
        self.changes += 1;
        discard(old);
        self.script.set_bot(a, self.bot.as_deref())
    }
}
fn discard(w: Shared) {
    if let Ok(w) = Rc::try_unwrap(w).map(RefCell::into_inner) {
        if !skald_work::alone() {
            skald_work::aside("old scene", move || drop(w));
        }
    }
}
fn fresh(a: &Assets) -> Replay {
    let s = &a.desk.settings;
    Replay { seed: SEED, settings: s.saved.clone(), actions: s.actions.clone(), ..Default::default() }
}

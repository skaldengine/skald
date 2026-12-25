mod talk;

pub use talk::key;

use crate::{invitation, place, signal};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;
use skald_core::{
    assets::Assets,
    files::{self, Workspace},
    input::Input,
    net::{Halt, HostOpts, Net},
    script::Game,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::PathBuf,
    rc::Rc,
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};
use talk::{console, keep, kept, people, room, say, stats};

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Opts {
    pub scene: Option<String>,
    pub port: Option<u16>,
    pub players: Option<usize>,
    pub name: String,
    pub tags: String,
    pub password: String,
    pub tokens: Option<PathBuf>,
    pub directory: Option<String>,
    pub room: bool,
    pub relay: Option<String>,
    pub relay_only: bool,
    pub local: bool,
    pub keep: Option<PathBuf>,
    pub world: Option<PathBuf>,
    pub seconds: Option<f32>,
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    signal::watch();
    let (words, begin) = (console(), Instant::now());
    let end = loop {
        match Server::open(root, game, o).and_then(|s| s.run(&words, begin)) {
            Ok(Halt::Restart) => say(json!({ "event": "restart" })),
            end => break end.map(|_| ()),
        }
    };
    signal::done();
    end
}
pub fn open(root: &Workspace, game: &str) -> Result<Assets> {
    let mut a = Assets::open(root, game)?;
    ensure!(
        files::exists(a.game.join("net.toml")),
        "'{game}' has no net.toml, so there is nothing to play together. See: skald docs networking"
    );
    let m = a.all_models()?;
    a.ready_unseen(&m)?;
    a.load_infos(&m)?;
    a.saves = Default::default();
    Ok(a)
}
struct Server<'a> {
    o: &'a Opts,
    a: Assets,
    g: Game,
    net: Rc<RefCell<Net>>,
    last: String,
}
impl<'a> Server<'a> {
    fn open(root: &Workspace, game: &str, o: &'a Opts) -> Result<Self> {
        let a = open(root, game)?;
        let g = match &o.world {
            Some(d) => Game::lasting(&a, o.scene.as_deref(), d)?,
            None => {
                let store = o.keep.as_deref().map(kept).transpose()?.unwrap_or_default();
                Game::new(&a, o.scene.as_deref().unwrap_or(&a.info.start), store)?
            }
        };
        let net = g.net.clone().context("net.toml is missing")?;
        let tokens = o.tokens.as_deref().map(key).transpose()?;
        {
            let mut n = net.borrow_mut();
            let base = HostOpts::default();
            n.can_halt = true;
            n.host(HostOpts {
                name: o.name.clone(),
                tags: o.tags.clone(),
                password: o.password.clone(),
                port: o.port,
                players: o.players,
                tokens,
                local: o.local || base.local,
                player: None,
                public: !o.local,
                room: o.room,
                relay: o.relay.clone(),
                direct: o.relay_only.then_some(false),
                ..base
            })?;
            if let Some(d) = &o.directory {
                n.list_at(place(d).with_context(|| format!("'{d}' cannot be found"))?);
            }
            let invite = invitation(&mut n, o.local);
            let scene = g.world.borrow().scene_name.clone();
            let mut open = json!({ "event": "open", "game": game, "scene": scene, "join": invite });
            if let Some(l) = &n.lasting {
                open["world"] = json!({ "name": l.name, "new": l.version.is_none(), "people": l.people.len() });
            }
            say(open);
            if let Some(c) = n.lasting.as_ref().and_then(|l| l.claim()) {
                let text = "nobody is a host of this world yet: who sends the command 'claim CODE' in the game is";
                say(json!({ "event": "claim", "code": c, "text": text }));
            }
        }
        Ok(Self { o, a, g, net, last: String::new() })
    }
    fn wrong(&mut self, e: anyhow::Error) {
        let e = format!("{e:#}");
        if e != self.last {
            say(json!({ "error": e }));
            self.last = e;
        }
    }
    fn hear(&mut self, line: &str) -> Option<Halt> {
        match line.trim() {
            "" => {}
            "quit" => return Some(Halt::Stop),
            "stats" => say(stats(&self.net.borrow_mut().stats())),
            order if order.starts_with('/') => {
                let answer = self.net.borrow_mut().order(None, order);
                say(json!({ "answer": answer }));
            }
            code => match self.g.eval(code) {
                Ok(t) => say(json!({ "result": t })),
                Err(e) => say(json!({ "error": format!("{e:#}") })),
            },
        }
        None
    }
    fn step(&mut self, rate: f32) {
        let input = Input { dt: 1.0 / rate, ..Default::default() };
        if let Err(e) = self.g.tick(&self.a, input, [1920, 1080]) {
            self.wrong(e);
            if let Err(e) = self.g.keep_after_error() {
                self.wrong(e);
            }
        }
        self.g.world.borrow_mut().audio.clear();
        self.g.replay.frames.clear();
        self.g.replay.evals.clear();
    }
    fn run(mut self, words: &Receiver<String>, begin: Instant) -> Result<Halt> {
        let rate = self.net.borrow().rules.desc.tick;
        let gap = Duration::from_secs_f64(1.0 / rate as f64);
        let (mut next, mut saved) = (Instant::now(), Instant::now());
        let (mut there, mut code) = (BTreeMap::new(), None);
        loop {
            while let Ok(l) = words.try_recv() {
                if let Some(h) = self.hear(&l) {
                    return self.end(h);
                }
            }
            if signal::asked() || self.o.seconds.is_some_and(|s| begin.elapsed().as_secs_f32() > s) {
                return self.end(Halt::Stop);
            }
            self.step(rate as f32);
            people(&self.net.borrow(), &mut there);
            room(&mut self.net.borrow_mut(), &mut code);
            let halt = self.net.borrow_mut().halt.take();
            if let Some(h) = halt {
                return self.end(h);
            }
            if saved.elapsed() > Duration::from_secs(1) {
                saved = Instant::now();
                if let Err(e) = keep(&self.g, self.o.keep.as_deref()) {
                    self.wrong(e);
                }
            }
            next += gap;
            match next.checked_duration_since(Instant::now()) {
                Some(d) => std::thread::sleep(d),
                None if next.elapsed() > Duration::from_millis(250) => next = Instant::now(),
                None => {}
            }
        }
    }
    fn end(mut self, h: Halt) -> Result<Halt> {
        let world = self.g.close_world(h);
        self.net.borrow_mut().leave();
        keep(&self.g, self.o.keep.as_deref())?;
        world.map(|_| h)
    }
}

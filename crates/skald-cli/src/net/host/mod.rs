//! `skald host`: Server ohne Bild und Ton. Schreibt Zeilen aus JSON, liest Befehle von der Eingabe.
mod talk;

pub use talk::key;

use super::signal;
use crate::link::{Link, invitation, place};
use anyhow::{Context, Result};
use serde_json::json;
use skald_core::{
    assets::Assets,
    files::Workspace,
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

#[derive(clap::Args)]
pub struct Opts {
    /// Scene, default is the start scene of the game. A world from --world goes on where it was
    #[arg(long)]
    scene: Option<String>,
    /// UDP port, default is the one in net.toml
    #[arg(long)]
    port: Option<u16>,
    /// Most players, default is the number in net.toml
    #[arg(long)]
    players: Option<usize>,
    /// Name in the lists of open games
    #[arg(long, default_value = "")]
    name: String,
    /// Text about the game for those who look for one, up to 128 bytes
    #[arg(long, value_name = "TEXT", default_value = "")]
    tags: String,
    #[arg(long, default_value = "")]
    password: String,
    /// File with a key: only players with a ticket from 'skald net token' may join
    #[arg(long, value_name = "FILE")]
    tokens: Option<PathBuf>,
    /// List the game in this directory, default is the one in net.toml
    #[arg(long, value_name = "ADDRESS")]
    directory: Option<String>,
    /// Open a room at the relay: others join with its code, and no router has to let anybody in
    #[arg(long)]
    room: bool,
    /// Relay for the room, default is the one in net.toml
    #[arg(long, value_name = "ADDRESS", requires = "room")]
    relay: Option<String>,
    /// Tell nobody in the room the address of this computer, everything goes through the relay
    #[arg(long, requires = "room")]
    relay_only: bool,
    /// Only for programs on this computer
    #[arg(long)]
    local: bool,
    /// Keep 'store' of the scripts in this file, so that it is still there after a restart
    #[arg(long, value_name = "FILE")]
    keep: Option<PathBuf>,
    /// Keep the whole world and everybody who was ever in it in this folder: 'skald docs worlds'
    #[arg(long, value_name = "FOLDER", conflicts_with = "keep")]
    world: Option<PathBuf>,
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
impl Opts {
    /// Für ein ausgeliefertes Spiel
    #[allow(dead_code)]
    pub fn of(l: Link, scene: Option<String>, players: Option<usize>) -> Self {
        Self {
            scene,
            port: l.port,
            players,
            name: l.name,
            tags: String::new(),
            password: l.password,
            tokens: None,
            directory: None,
            room: l.room,
            relay: l.relay,
            relay_only: l.relay_only,
            local: l.local,
            keep: None,
            world: None,
            seconds: None,
        }
    }
    /// Was er behält: `store` in einer Datei oder die ganze Welt in einem Ordner
    #[allow(dead_code)]
    pub fn keeps(self, keep: Option<PathBuf>, world: Option<PathBuf>) -> Self {
        Self { keep, world, ..self }
    }
}
/// Läuft, bis jemand ihn beendet. Bei einem Neustart liest er die Dateien des Spiels noch einmal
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
struct Server<'a> {
    o: &'a Opts,
    a: Assets,
    g: Game,
    net: Rc<RefCell<Net>>,
    /// Der letzte Fehler. Derselbe steht nicht zweimal nacheinander da
    last: String,
}
impl<'a> Server<'a> {
    fn open(root: &Workspace, game: &str, o: &'a Opts) -> Result<Self> {
        let a = super::open(root, game)?;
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
    /// Eine Zeile von der Eingabe. Kommt etwas zurück, ist Schluss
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
            // Ein Fehler im Skript soll nicht alle hinauswerfen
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
                // Zu weit zurück holt niemand mehr auf
                None if next.elapsed() > Duration::from_millis(250) => next = Instant::now(),
                None => {}
            }
        }
    }
    /// Alles sichern, sich verabschieden, den Anschluss freigeben
    fn end(mut self, h: Halt) -> Result<Halt> {
        let world = self.g.close_world(h);
        self.net.borrow_mut().leave();
        keep(&self.g, self.o.keep.as_deref())?;
        world.map(|_| h)
    }
}

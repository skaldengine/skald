//! `skald host`: Server ohne Bild und Ton. Schreibt Zeilen aus JSON, liest Befehle von der Eingabe.
use crate::link::{Link, invitation, place};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use skald_core::files::Workspace;
use skald_core::{
    input::Input,
    net::{HostOpts, Net},
    script::Game,
};
use skald_net::secret::unspell_key;
use std::{
    collections::BTreeMap,
    io::{BufRead, ErrorKind},
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, channel},
    time::{Duration, Instant},
};

#[derive(clap::Args)]
pub struct Opts {
    /// Scene, default is the start scene of the game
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
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
impl Opts {
    /// Für ein ausgeliefertes Spiel
    #[allow(dead_code)]
    pub fn of(l: Link, scene: Option<String>, keep: Option<PathBuf>, players: Option<usize>) -> Self {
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
            keep,
            seconds: None,
        }
    }
}
fn say(v: Value) {
    println!("{v}");
}
/// Zeilen von der Eingabe, ohne auf sie zu warten
fn console() -> Receiver<String> {
    let (tx, rx) = channel();
    let read = move || {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    };
    let _ = std::thread::Builder::new().name("console".into()).spawn(read);
    rx
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    let a = super::open(root, game)?;
    let scene = o.scene.clone().unwrap_or_else(|| a.info.start.clone());
    let store = o.keep.as_deref().map(kept).transpose()?.unwrap_or_default();
    let mut g = Game::new(&a, &scene, store)?;
    let net = g.net.clone().context("net.toml is missing")?;
    let tokens = o.tokens.as_deref().map(key).transpose()?;
    let rate = {
        let mut n = net.borrow_mut();
        let base = HostOpts::default();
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
        say(json!({ "event": "open", "game": game, "scene": scene, "join": invite }));
        n.rules.desc.tick
    };
    let (words, begin) = (console(), Instant::now());
    let gap = Duration::from_secs_f64(1.0 / rate as f64);
    let (mut next, mut there, mut last) = (begin, BTreeMap::new(), String::new());
    let (mut saved, mut code) = (begin, None);
    loop {
        while let Ok(l) = words.try_recv() {
            match l.trim() {
                "" => {}
                "quit" => {
                    net.borrow_mut().leave();
                    return keep(&g, o.keep.as_deref());
                }
                "stats" => say(stats(&net.borrow_mut().stats())),
                code => match g.eval(code) {
                    Ok(t) => say(json!({ "result": t })),
                    Err(e) => say(json!({ "error": format!("{e:#}") })),
                },
            }
        }
        if o.seconds.is_some_and(|s| begin.elapsed().as_secs_f32() > s) {
            net.borrow_mut().leave();
            return keep(&g, o.keep.as_deref());
        }
        let input = Input { dt: 1.0 / rate as f32, ..Default::default() };
        if let Err(e) = g.tick(&a, input, [1920, 1080]) {
            // Ein Fehler im Skript soll nicht alle hinauswerfen
            let e = format!("{e:#}");
            if e != last {
                say(json!({ "error": e }));
                last = e;
            }
        }
        g.world.borrow_mut().audio.clear();
        g.replay.frames.clear();
        g.replay.evals.clear();
        people(&net.borrow(), &mut there);
        room(&mut net.borrow_mut(), &mut code);
        if saved.elapsed() > Duration::from_secs(1) {
            saved = Instant::now();
            if let Err(e) = keep(&g, o.keep.as_deref()) {
                let e = format!("{e:#}");
                if e != last {
                    say(json!({ "error": e }));
                    last = e;
                }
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
/// `store` vom letzten Mal. Eine beschädigte Datei ist ein Fehler, sonst wäre nach dem ersten Schreiben alles weg
fn kept(p: &Path) -> Result<Map<String, Value>> {
    match std::fs::read(p) {
        Ok(b) => serde_json::from_slice(&b)
            .with_context(|| format!("{} is damaged. Repair it, or give --keep another file", p.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Map::new()),
        Err(e) => Err(e).with_context(|| format!("{} cannot be read", p.display())),
    }
}
/// `store` schreiben, wenn sich etwas geändert hat: erst daneben, dann an seinen Platz
fn keep(g: &Game, p: Option<&Path>) -> Result<()> {
    let Some(p) = p else { return Ok(()) };
    let mut w = g.world.borrow_mut();
    if !w.store_dirty {
        return Ok(());
    }
    let tmp = p.with_extension("tmp");
    let all = serde_json::to_vec_pretty(&w.store)?;
    std::fs::write(&tmp, all)
        .and_then(|_| skald_files::replace(&tmp, p))
        .with_context(|| format!("{} cannot be written", p.display()))?;
    w.store_dirty = false;
    Ok(())
}
fn stats(all: &[(&str, f64)]) -> Value {
    Value::Object(all.iter().map(|(k, v)| (k.to_string(), json!((v * 1000.0).round() / 1000.0))).collect())
}
/// Der Code des Raums, sobald der Vermittler ihn hat
fn room(n: &mut Net, old: &mut Option<String>) {
    let code = n.room_code();
    if code.is_some() && code != *old {
        say(json!({ "event": "room", "join": code }));
        *old = code;
    }
}
/// Wer kam, wer ging
fn people(n: &Net, there: &mut BTreeMap<u32, (usize, String)>) {
    let now: BTreeMap<_, _> = n.crowd().map(|(k, p)| (p.serial, (k + 1, p.name.clone()))).collect();
    for (_, (k, name)) in now.iter().filter(|p| !there.contains_key(p.0)) {
        say(json!({ "event": if n.is_watcher(k - 1) { "watch" } else { "join" }, "player": k, "name": name }));
    }
    for (_, (k, name)) in there.iter().filter(|p| !now.contains_key(p.0)) {
        say(json!({ "event": if n.is_watcher(k - 1) { "unwatch" } else { "leave" }, "player": k, "name": name }));
    }
    *there = now;
}
/// Schlüssel für Eintrittskarten aus einer Datei
pub fn key(p: &Path) -> Result<skald_net::secret::Key> {
    let t = std::fs::read_to_string(p).with_context(|| {
        format!("{} cannot be read. 'skald net token --new-key {}' makes a key", p.display(), p.display())
    })?;
    let k = unspell_key(t.trim());
    ensure!(k.is_some(), "{} does not contain a key from 'skald net token --new-key'", p.display());
    k.context("key")
}

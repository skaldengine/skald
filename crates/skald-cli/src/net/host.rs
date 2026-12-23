//! `skald host`: Server ohne Bild und Ton. Schreibt Zeilen aus JSON, liest Befehle von der Eingabe.
use crate::link::{Link, invitation, place};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_core::{
    input::Input,
    net::{HostOpts, Net},
    script::Game,
};
use skald_net::secret::unspell_key;
use std::{
    collections::BTreeMap,
    io::BufRead,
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
    /// Only for programs on this computer
    #[arg(long)]
    local: bool,
    /// Stop after this many seconds
    #[arg(long)]
    seconds: Option<f32>,
}
impl Opts {
    /// Für ein ausgeliefertes Spiel
    #[allow(dead_code)]
    pub fn of(l: Link, scene: Option<String>) -> Self {
        Self {
            scene,
            port: l.port,
            players: None,
            name: l.name,
            tags: String::new(),
            password: l.password,
            tokens: None,
            directory: None,
            local: l.local,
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
    let mut g = Game::new(&a, &scene, Default::default())?;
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
    loop {
        while let Ok(l) = words.try_recv() {
            match l.trim() {
                "" => {}
                "quit" => {
                    net.borrow_mut().leave();
                    return Ok(());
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
            return Ok(());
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
        next += gap;
        match next.checked_duration_since(Instant::now()) {
            Some(d) => std::thread::sleep(d),
            // Zu weit zurück holt niemand mehr auf
            None if next.elapsed() > Duration::from_millis(250) => next = Instant::now(),
            None => {}
        }
    }
}
fn stats(all: &[(&str, f64)]) -> Value {
    Value::Object(all.iter().map(|(k, v)| (k.to_string(), json!((v * 1000.0).round() / 1000.0))).collect())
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

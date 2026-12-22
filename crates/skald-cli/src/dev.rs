//! Dev-Modus: Dateien beobachten, sofort neu laden, vorher und nachher vergleichen, Befehle annehmen.
use crate::{
    commands::{self, measure, r2, warnings},
    engine::{Engine, Eye, Img},
    session::Session,
};
use anyhow::{Context, Result};
use notify::{RecursiveMode, Watcher};
use serde_json::{Map, Value, json};
use skald_asset::{Mesh, Texture};
use skald_core::assets::Cooker;
use skald_render::MaterialDesc;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{Receiver, Sender, channel},
    },
    time::{Duration, Instant},
};

struct Request {
    cmd: String,
    args: Map<String, Value>,
    reply: Sender<Value>,
}
enum Cooked {
    Model(String, Result<Box<Mesh>>),
    Set(String, Result<Box<[Texture; 3]>>),
}
/// Was eine geänderte Datei auslöst
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Debug)]
enum Kind {
    Shader,
    Materials,
    Anims,
    World,
    Sound,
    Model(String),
    Set(String),
}

pub struct Dev {
    root: PathBuf,
    game: PathBuf,
    /// Ausgaben: Bilder, Berichte
    pub dir: PathBuf,
    /// Ansicht für Bilder und Vergleiche. Leer = Spielkamera
    pub eye: Eye,
    pub mats: Vec<(String, MaterialDesc)>,
    pub last: Option<Value>,
    pub quit: bool,
    id: u64,
    files: Receiver<PathBuf>,
    _watch: notify::RecommendedWatcher,
    /// Geänderte Dateien, die noch zur Ruhe kommen
    open: BTreeMap<PathBuf, Instant>,
    requests: Receiver<Request>,
    cook: (Sender<Cooked>, Receiver<Cooked>),
    cooking: usize,
}

fn info(root: &Path) -> PathBuf {
    root.join("cache/dev.json")
}
/// Verbindung zum laufenden Dev-Modus dieses Projekts.
pub fn connect(root: &Path) -> Option<(TcpStream, String)> {
    let j: Value = serde_json::from_slice(&std::fs::read(info(root)).ok()?).ok()?;
    let port = j["port"].as_u64()? as u16;
    let s = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(400)).ok()?;
    Some((s, j["token"].as_str()?.to_string()))
}

impl Dev {
    pub fn start(root: &Path, game: &str) -> Result<Self> {
        anyhow::ensure!(
            connect(root).is_none(),
            "A dev mode is already running for this project. End it with 'skald quit'."
        );
        let dir = root.join("cache/dev");
        std::fs::create_dir_all(&dir)?;
        let gd = root.join("games").join(game);
        let (tx, files) = channel();
        let mut w = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
            if let Ok(e) = e
                && !matches!(e.kind, notify::EventKind::Access(_))
            {
                e.paths.into_iter().for_each(|p| drop(tx.send(p)));
            }
        })?;
        w.watch(&gd, RecursiveMode::Recursive).with_context(|| format!("{} is missing", gd.display()))?;
        for d in ["shaders", "cache/art/models", "cache/art/textures", "cache/art/sounds"] {
            let d = root.join(d);
            std::fs::create_dir_all(&d)?;
            w.watch(&d, RecursiveMode::NonRecursive)?;
        }
        let requests = serve(root, game)?;
        Ok(Self {
            root: root.into(),
            game: gd,
            dir,
            eye: Eye::default(),
            mats: vec![],
            last: None,
            quit: false,
            id: 0,
            files,
            _watch: w,
            open: BTreeMap::new(),
            requests,
            cook: channel(),
            cooking: 0,
        })
    }

    /// Dev-Modus ohne Fenster: rechnet nur, wenn ein Befehl oder eine Datei kommt.
    pub fn headless(root: &Path, game: &str, scene: Option<&str>, size: [u32; 2], validate: bool) -> Result<()> {
        let mut d = Self::start(root, game)?;
        let gpu = crate::boot::gpu(None, validate, root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let mut s = loop {
            let r = Engine::load(&gpu, root, game, scene)
                .and_then(|(a, r)| Engine::new(gpu.clone(), a, r, scene, size, Default::default()));
            match r {
                Ok(e) => break Session::new(e),
                Err(e) => {
                    log::error!("{e:#}");
                    log::info!("Waiting for a fix …");
                    loop {
                        if d.touched() {
                            break;
                        }
                        // Befehle bekommen den Ladefehler als Antwort
                        while let Ok(r) = d.requests.try_recv() {
                            if r.cmd == "quit" {
                                r.reply.send(json!({"ok": true})).ok();
                                return Ok(());
                            }
                            r.reply.send(json!({"error": format!("Loading failed: {e:#}")})).ok();
                        }
                        std::thread::sleep(Duration::from_millis(60));
                    }
                }
            }
        };
        s.paused = true;
        s.auto_scale = false;
        s.advance(skald_core::input::Input { dt: 1.0 / 60.0, ..Default::default() }, 2, &Eye::default())?;
        log::info!("Ready. Try: skald look, skald state, skald docs commands");
        while !d.pump(&mut s)? {
            std::thread::sleep(Duration::from_millis(8));
        }
        Ok(())
    }

    /// Hat sich irgendeine Datei geändert? Für den Neustart nach einem Ladefehler.
    pub fn touched(&mut self) -> bool {
        self.collect();
        let done = !self.open.is_empty() && self.open.values().all(|t| t.elapsed() > Duration::from_millis(300));
        if done {
            self.open.clear();
        }
        done
    }
    fn collect(&mut self) {
        while let Ok(p) = self.files.try_recv() {
            if self.kind(&p).is_some() {
                self.open.insert(p, Instant::now());
            }
        }
    }
    fn kind(&self, p: &Path) -> Option<Kind> {
        let ext = p.extension()?.to_str()?;
        let stem = p.file_stem()?.to_str()?.to_string();
        if let Ok(r) = p.strip_prefix(&self.game) {
            let top = r.components().next()?.as_os_str().to_str()?;
            return match (top, ext) {
                ("materials.toml", _) => Some(Kind::Materials),
                ("anims", "toml") => Some(Kind::Anims),
                ("pictures", _) => None,
                (_, "toml" | "luau") => Some(Kind::World),
                _ => self.raw(p, ext, stem),
            };
        }
        if ext == "slang" { Some(Kind::Shader) } else { self.raw(p, ext, stem) }
    }
    /// Modelle, Bilder und Klänge, egal ob im Spiel oder in `cache/art`
    fn raw(&self, p: &Path, ext: &str, stem: String) -> Option<Kind> {
        match ext {
            "skraw" => Some(Kind::Model(stem)),
            "png" if p.parent()?.ends_with("textures") => Some(Kind::Set(stem.rsplit_once('_')?.0.into())),
            "wav" | "ogg" => Some(Kind::Sound),
            _ => None,
        }
    }

    /// Einmal je Bild: Dateien und Befehle abarbeiten. Rückgabe: beenden.
    pub fn pump(&mut self, s: &mut Session) -> Result<bool> {
        if self.mats.is_empty() {
            self.mats = s.e.a.materials()?;
        }
        self.reload(s)?;
        while let Ok(r) = self.requests.try_recv() {
            let t = Instant::now();
            let v = match commands::run(self, s, &r.cmd, &r.args) {
                Ok(v) => json!({"ok": v}),
                Err(e) => json!({"error": format!("{e:#}")}),
            };
            log::info!("Command {} {} ({:.0} ms)", r.cmd, Value::Object(r.args), t.elapsed().as_secs_f32() * 1000.0);
            r.reply.send(v).ok();
        }
        Ok(self.quit)
    }
    /// Warten, bis gespeicherte Dateien angekommen und verarbeitet sind.
    pub fn settle_files(&mut self, s: &mut Session, quiet: Duration) -> Result<()> {
        std::thread::sleep(quiet.min(Duration::from_millis(250)));
        let t = Instant::now();
        loop {
            self.reload(s)?;
            if self.open.is_empty() && self.cooking == 0 || t.elapsed() > Duration::from_secs(180) {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    /// Bild vom jetzigen Moment, unabhängig vom Verlauf davor.
    pub fn picture(&mut self, s: &mut Session, frames: u32, ui: bool) -> Result<Img> {
        let mut keep = std::mem::take(&mut s.e.game.world.borrow_mut().ui.items);
        // Dev-Anzeige gehört nicht ins Bild
        keep.truncate(s.game_ui(keep.len()));
        if ui {
            s.e.game.world.borrow_mut().ui.items.clone_from(&keep);
        }
        let i = s.e.settle(&self.eye, frames, true);
        s.e.game.world.borrow_mut().ui.items = keep;
        i
    }

    fn reload(&mut self, s: &mut Session) -> Result<()> {
        self.collect();
        // Programme schreiben Dateien oft in mehreren Schritten: kurz warten, bis Ruhe ist
        let wait = |p: &Path| {
            Duration::from_millis(if p.extension().is_some_and(|e| ["toml", "luau", "slang"].iter().any(|x| e == *x)) {
                120
            } else {
                500
            })
        };
        if self.open.iter().any(|(p, t)| t.elapsed() < wait(p)) {
            return Ok(());
        }
        let files: Vec<PathBuf> = std::mem::take(&mut self.open).into_keys().collect();
        let mut kinds: BTreeSet<Kind> = files.iter().filter_map(|p| self.kind(p)).collect();
        // Große Dateien nebenher aufbereiten, das Spiel läuft so lange weiter
        for k in kinds.clone() {
            let (tx, c): (_, Cooker) = (self.cook.0.clone(), s.e.a.cook.clone());
            match k.clone() {
                Kind::Model(n) if s.e.r.res.mesh_ids.contains_key(&n) => {
                    drop(std::thread::spawn(move || tx.send(Cooked::Model(n.clone(), c.mesh(&n).map(Box::new)))))
                }
                Kind::Set(n) if s.e.r.res.sets.contains_key(&n) => {
                    drop(std::thread::spawn(move || tx.send(Cooked::Set(n.clone(), c.set(&n).map(Box::new)))))
                }
                Kind::Model(_) | Kind::Set(_) => {
                    // Noch unbenutzt: wird geladen, sobald eine Szene es braucht. Vielleicht hat sie genau darauf gewartet
                    kinds.remove(&k);
                    if s.banner.is_some() {
                        kinds.insert(Kind::World);
                    }
                    continue;
                }
                _ => continue,
            }
            self.cooking += 1;
            kinds.remove(&k);
            let what = match &k {
                Kind::Model(n) => format!("model {n}"),
                Kind::Set(n) => format!("texture {n}"),
                k => format!("{k:?}"),
            };
            s.note = Some((format!("Preparing {what} …"), Instant::now()));
        }
        let mut cooked = vec![];
        while let Ok(c) = self.cook.1.try_recv() {
            self.cooking -= 1;
            cooked.push(c);
        }
        if kinds.is_empty() && cooked.is_empty() {
            return Ok(());
        }
        let mut names: Vec<String> = files
            .iter()
            .filter(|p| self.kind(p).is_some_and(|k| kinds.contains(&k)))
            .map(|p| p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/"))
            .collect();
        names.extend(cooked.iter().map(|c| match c {
            Cooked::Model(n, _) => format!("model {n}"),
            Cooked::Set(n, _) => format!("texture {n}"),
        }));
        if names.len() > 6 {
            let n = names.len() - 5;
            names.truncate(5);
            names.push(format!("and {n} more"));
        }
        self.apply(s, kinds, cooked, names)
    }

    /// Änderungen einspielen und mit dem Stand davor vergleichen.
    fn apply(&mut self, s: &mut Session, kinds: BTreeSet<Kind>, cooked: Vec<Cooked>, files: Vec<String>) -> Result<()> {
        let t = Instant::now();
        let visual = !cooked.is_empty() || kinds.iter().any(|k| *k != Kind::Sound);
        let before = if visual {
            Some((self.picture(s, 24, !self.eye.free())?, sum(&measure(&mut s.e, &self.eye, 6)?), s.e.gpu.memory().0))
        } else {
            None
        };
        let mut errors = vec![];
        let mut world = false;
        let mut anims = false;
        for k in &kinds {
            let r = match k {
                Kind::Shader => s.e.r.pipelines.refresh().map(drop),
                Kind::Materials => self.materials(s),
                Kind::Anims => {
                    anims = true;
                    s.e.game.world.borrow_mut().reload_anims(&s.e.a)
                }
                Kind::Sound => {
                    let d = s.e.a.sounds();
                    if let Some(x) = &mut s.e.audio {
                        x.load(&d);
                    }
                    Ok(())
                }
                _ => {
                    world = true;
                    Ok(())
                }
            };
            if let Err(e) = r {
                errors.push(format!("{e:#}"));
            }
        }
        let mut commit = false;
        let mut skinned = false;
        for c in cooked {
            let r = match c {
                // Gehört zu einer anderen Szene, die gerade nicht geladen ist
                Cooked::Set(n, Ok(_)) if s.e.r.res.partial && !s.e.r.res.sets.contains_key(&n) => Ok(()),
                Cooked::Model(n, Ok(m)) if s.e.r.res.partial && !s.e.r.res.mesh_ids.contains_key(&n) => {
                    s.e.a.models.insert(n, Arc::new(m.info));
                    world = true;
                    Ok(())
                }
                Cooked::Set(n, r) => {
                    r.and_then(|t| s.e.r.res.set(&n, &t)).and_then(|_| s.e.r.res.set_materials(&self.mats))
                }
                Cooked::Model(n, r) => r.and_then(|m| {
                    skinned |= !m.info.bones.is_empty();
                    s.e.r.res.mesh(&n, &m)?;
                    s.e.a.models.insert(n, Arc::new(m.info.clone()));
                    world = true;
                    Ok(())
                }),
            };
            commit = true;
            if let Err(e) = r {
                errors.push(format!("{e:#}"));
            }
        }
        if skinned {
            // Verformbare Kopien gehören zum alten Netz
            s.e.gpu.wait_idle();
            s.e.slots = Default::default();
            s.e.r.res.drop_skinned();
        }
        if commit && let Err(e) = s.e.r.res.commit() {
            errors.push(format!("{e:#}"));
        }
        // Skript stand mit Fehler: neue Animationen können ihn behoben haben
        world |= anims && s.error.is_some();
        if world {
            let r = self.world(s);
            match r {
                Ok(()) => s.error = None,
                Err(e) => errors.push(format!("{e:#}")),
            }
        }
        s.banner = (!errors.is_empty()).then(|| errors.join("\n"));
        self.id += 1;
        let mut rep = json!({"id": self.id, "files": files, "errors": errors, "ms": (t.elapsed().as_secs_f32() * 1000.0).round()});
        let mut text = files.join(", ");
        if let Some((a, ga, ma)) = before {
            let b = self.picture(s, 24, !self.eye.free())?;
            let gb = sum(&measure(&mut s.e, &self.eye, 6)?);
            let (share, area, map) = a.diff(&b);
            let p = |n: &str| self.dir.join(n);
            a.save(&p("before.png"))?;
            b.save(&p("after.png"))?;
            Img::sheet(&[a.half(2), b.half(2), map.half(2)], 3).save(&p("compare.png"))?;
            rep["changed_percent"] = json!(r2(share * 100.0));
            rep["area"] = json!(area);
            rep["gpu_ms"] = json!({"before": r2(ga), "after": r2(gb)});
            rep["vram_mb"] = json!({"before": ma >> 20, "after": s.e.gpu.memory().0 >> 20});
            rep["images"] = json!([p("compare.png"), p("after.png")]);
            let mut w = warnings(s, gb);
            if gb > ga * 1.12 && gb - ga > 0.4 {
                w.insert(0, format!("This change costs {:.1} ms more per frame ({:.1} → {:.1})", gb - ga, ga, gb));
            }
            if errors.is_empty() && share == 0.0 {
                w.push("Nothing visible has changed in the picture. Is it the right view? 'skald look --at <entity>' sets it".into());
            }
            rep["warnings"] = json!(w);
            text = format!("{text}: {:.1} % changed, {gb:.1} ms", share * 100.0);
        }
        std::fs::write(self.dir.join("change.json"), serde_json::to_vec_pretty(&rep)?)?;
        if errors.is_empty() {
            log::info!("Reloaded: {text} ({:.0} ms)", t.elapsed().as_secs_f32() * 1000.0);
        } else {
            errors.iter().for_each(|e| log::error!("{e}"));
        }
        s.note = Some((text, Instant::now()));
        self.last = Some(rep);
        Ok(())
    }
    fn materials(&mut self, s: &mut Session) -> Result<()> {
        let m = s.e.a.materials()?;
        let scene = s.e.game.world.borrow().scene_name.clone();
        for n in s.e.a.needs(Some(&scene))?.sets {
            if !s.e.r.res.sets.contains_key(&n) {
                let t = s.e.a.set(&n)?;
                s.e.r.res.set(&n, &t)?;
            }
        }
        if let Err(e) = s.e.r.res.set_materials(&m).and_then(|_| s.e.r.res.commit()) {
            s.e.r.res.set_materials(&self.mats)?;
            s.e.r.res.commit()?;
            return Err(e);
        }
        self.mats = m;
        Ok(())
    }
    /// Szene, Figuren und Skripte neu aufbauen und dieselben Eingaben bis zum selben Moment nachspielen.
    fn world(&mut self, s: &mut Session) -> Result<()> {
        let g: skald_core::assets::GameInfo = s.e.a.toml("game.toml")?;
        s.e.a.info = g;
        let scene = s.e.game.world.borrow().scene_name.clone();
        let need = s.e.a.needs(Some(&scene))?;
        s.e.a.upload(&mut s.e.r, &need)?;
        let n = s.e.game.replay.frames.len();
        let g = match s.e.game.resimulate(&s.e.a, n, Duration::from_secs(5)) {
            Ok(g) => g,
            Err(e) => {
                // Zu lang oder alte Eingaben passen nicht mehr: Szene frisch beginnen, wenn sie an sich läuft
                let sc = s.e.game.world.borrow().scene_name.clone();
                let st = s.e.game.world.borrow().store.clone();
                let mut g = skald_core::script::Game::new(&s.e.a, &sc, st)?;
                for _ in 0..30 {
                    g.tick(&s.e.a, skald_core::input::Input { dt: 1.0 / 60.0, ..Default::default() }, s.e.size)?;
                }
                if !format!("{e:#}").contains("takes longer than") {
                    return Err(e);
                }
                log::warn!("{e:#}. The scene starts from the beginning.");
                g
            }
        };
        s.e.replace(g)?;
        Ok(())
    }
}
impl Drop for Dev {
    fn drop(&mut self) {
        std::fs::remove_file(info(&self.root)).ok();
    }
}
fn sum(t: &[(String, f32)]) -> f32 {
    t.iter().map(|x| x.1).sum()
}

/// Nimmt Befehle nur von diesem Rechner an, nur mit dem Schlüssel aus `cache/dev.json`.
fn serve(root: &Path, game: &str) -> Result<Receiver<Request>> {
    let l = TcpListener::bind(("127.0.0.1", 0))?;
    let port = l.local_addr()?.port();
    let mut key = [0u8; 16];
    key.iter_mut()
        .for_each(|b| *b = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), Instant::now()) as u8);
    let token: String = key.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(
        info(root),
        serde_json::to_vec(&json!({"port": port, "token": token, "pid": std::process::id(), "game": game}))?,
    )?;
    let (tx, rx) = channel();
    std::thread::Builder::new().name("commands".into()).spawn(move || {
        for s in l.incoming().flatten() {
            let (tx, token) = (tx.clone(), token.clone());
            std::thread::spawn(move || talk(s, tx, &token));
        }
    })?;
    Ok(rx)
}
fn talk(s: TcpStream, tx: Sender<Request>, token: &str) -> Option<()> {
    let mut out = s.try_clone().ok()?;
    let mut r = BufReader::new(std::io::Read::take(s, 16 << 20));
    let mut line = String::new();
    while r.read_line(&mut line).ok()? > 0 {
        let j: Value = serde_json::from_str(&line).ok()?;
        // Falscher Schlüssel oder etwas anderes als unser Protokoll: sofort auflegen
        if j["token"].as_str()? != token {
            return None;
        }
        let (reply, back) = channel();
        tx.send(Request {
            cmd: j["cmd"].as_str()?.into(),
            args: j["args"].as_object().cloned().unwrap_or_default(),
            reply,
        })
        .ok()?;
        let v = back.recv().unwrap_or(json!({"error": "The dev mode has ended"}));
        out.write_all(format!("{v}\n").as_bytes()).ok()?;
        line.clear();
    }
    None
}
/// Einen Befehl schicken und auf die Antwort warten.
pub fn ask(root: &Path, cmd: &str, args: Map<String, Value>) -> Result<Value> {
    let (mut s, token) = connect(root)
        .context("The dev mode is not running. Start it with 'skald dev' (window) or 'skald dev --headless'.")?;
    s.write_all(format!("{}\n", json!({"token": token, "cmd": cmd, "args": args})).as_bytes())?;
    let mut l = String::new();
    BufReader::new(s).read_line(&mut l)?;
    let mut v: Value = serde_json::from_str(&l).context("The dev mode did not answer")?;
    if let Some(e) = v.get("error") {
        anyhow::bail!("{}", e.as_str().unwrap_or("unknown error"));
    }
    Ok(v["ok"].take())
}
/// Dev-Modus ohne Fenster im Hintergrund starten, falls keiner läuft.
pub fn ensure(root: &Path, game: &str) -> Result<()> {
    if connect(root).is_some() {
        return Ok(());
    }
    let dir = root.join("cache/dev");
    std::fs::create_dir_all(&dir)?;
    let log = std::fs::File::create(dir.join("log.txt"))?;
    let mut c = std::process::Command::new(std::env::current_exe()?);
    c.args(["--game", game, "dev", "--headless"])
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    let mut child = c.spawn()?;
    let t = Instant::now();
    while connect(root).is_none() {
        if child.try_wait()?.is_some() || t.elapsed() > Duration::from_secs(60) {
            anyhow::bail!(
                "The dev mode did not start:\n{}",
                std::fs::read_to_string(dir.join("log.txt")).unwrap_or_default()
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

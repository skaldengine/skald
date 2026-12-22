//! Prüfen, testen, Bilder vergleichen, ausliefern, nachschlagen.
use crate::{
    boot,
    client::help,
    commands::{COMMANDS, measure},
    engine::{Engine, Eye, Img},
};
use anyhow::{Context, Result};
use glam::Vec3;
use rayon::prelude::*;
use serde::Deserialize;
use serde_json::json;
use skald_core::{
    assets::Assets,
    input::Input,
    scene::CutDesc,
    script::{Game, compile},
    world::AudioCmd,
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

macro_rules! pages { ($($n:literal),*) => { &[$(($n, include_str!(concat!("../../../docs/en/", $n, ".md")))),*] } }
/// Die englische Anleitung aus `docs/en`, fest eingebaut
pub const DOCS: &[(&str, &str)] = pages!(
    "getting-started",
    "agents",
    "cli",
    "scene-format",
    "scripting",
    "animation",
    "cutscenes",
    "testing",
    "performance",
    "architecture",
    "limitations"
);
/// Kurze und frühere Namen
const ALIAS: [(&str, &str); 10] = [
    ("start", "getting-started"),
    ("scripts", "scripting"),
    ("formats", "scene-format"),
    ("graphics", "performance"),
    ("mcp", "agents"),
    ("skripte", "scripting"),
    ("formate", "scene-format"),
    ("grafik", "performance"),
    ("befehle", "commands"),
    ("help", "topics"),
];
fn topics() -> String {
    let list: String = DOCS
        .iter()
        .map(|(n, t)| format!("  {n:<16} {}\n", t.lines().next().unwrap_or("").trim_start_matches("# ")))
        .collect();
    format!(
        "Topics for 'skald docs <topic>':\n{list}  {:<16} All live commands with their arguments\nAny other word is searched for in all of them.\n",
        "commands"
    )
}
/// Ein Thema ausgeben oder, wenn es keins ist, alle Zeilen mit diesen Wörtern
pub fn docs(topic: Option<&str>) -> Result<String> {
    let t = topic.unwrap_or("getting-started").trim().to_lowercase();
    let name = ALIAS.iter().find(|a| a.0 == t).map_or(t.as_str(), |a| a.1);
    if name == "topics" || name.is_empty() {
        return Ok(topics());
    }
    if name == "commands" {
        return Ok(format!(
            "# Commands for the running dev mode\n\n```\n{}```\n",
            COMMANDS.iter().map(help).collect::<Vec<_>>().join("\n")
        ));
    }
    if let Some(d) = DOCS.iter().find(|d| d.0 == name) {
        let text: String = d.1.lines().filter(|l| !l.starts_with("<!--")).flat_map(|l| [l, "\n"]).collect();
        return Ok(if topic.is_none() { format!("{text}\n{}", topics()) } else { text });
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    let (mut out, mut n) = (String::new(), 0);
    for (page, text) in DOCS {
        let (mut section, mut shown) = ("", "");
        for l in text.lines() {
            if l.starts_with('#') {
                section = l.trim_start_matches(['#', ' ']);
            }
            let low = l.to_lowercase();
            if words.iter().all(|w| low.contains(w)) {
                n += 1;
                if n > 60 {
                    return Ok(out + "… more lines match. Add a word to narrow the search.\n");
                }
                if section != shown || shown.is_empty() {
                    out += &format!("\n{page}: {section}\n");
                    shown = section;
                }
                if !l.starts_with('#') {
                    out += &format!("  {}\n", l.trim());
                }
            }
        }
    }
    anyhow::ensure!(n > 0, "'{t}' is neither a topic nor found in the documentation.\n{}", topics().trim_end());
    Ok(out.trim_start().into())
}

fn step() -> Input {
    Input { dt: 1.0 / 60.0, ..Default::default() }
}
fn files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

/// Texte, die das fertige Spiel braucht, samt Unterordnern: alles außer Testspielern und Vergleichsbildern.
fn shipped(game: &Path) -> Vec<PathBuf> {
    let mut v = vec![];
    ["toml", "luau"].iter().for_each(|x| files(game, x, &mut v));
    v.retain(|p| !["bots", "pictures", "pictures.toml"].iter().any(|n| p.starts_with(game.join(n))));
    v
}
/// Namen aus `story.hook("name", …)`. `None`, wenn das Skript einen Namen erst zur Laufzeit bildet.
fn hooks(src: &str) -> Option<Vec<String>> {
    let name = |s: &str| {
        let s = s.trim_start();
        let q = s.chars().next().filter(|c| "\"'".contains(*c))?;
        s[1..].split(q).next().map(String::from)
    };
    src.split("hook(").skip(1).map(name).collect()
}

/// Alles prüfen, was ohne Grafikkarte geht. Rückgabe: Fehlerliste.
pub fn check(root: &Path, game: &str) -> Result<Vec<String>> {
    let mut a = Assets::open(root, game)?;
    let mut err = BTreeSet::new();
    let mut lua = vec![];
    files(&a.game, "luau", &mut lua);
    for f in &lua {
        if let Err(e) = compile(f) {
            err.insert(format!("{e:#}"));
        }
    }
    let hooks: Option<Vec<Vec<String>>> =
        lua.iter().map(|f| hooks(&std::fs::read_to_string(f).unwrap_or_default())).collect();
    let mut sounds = BTreeSet::new();
    for d in a.sounds() {
        for f in std::fs::read_dir(d)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|f| f.path().extension().is_some_and(|x| x == "wav" || x == "ogg"))
        {
            let n = f.path().file_stem().unwrap_or_default().to_string_lossy().into_owned();
            sounds.insert(n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string());
            sounds.insert(n);
        }
    }
    let sound = |n: &str, at: &str, err: &mut BTreeSet<String>| {
        if !sounds.is_empty() && !sounds.contains(n) {
            err.insert(format!("{at}: sound '{n}' is neither in sounds/ nor in cache/art/sounds"));
        }
    };
    for c in a.list("cutscenes", "toml") {
        match a.toml::<CutDesc>(&format!("cutscenes/{c}.toml")) {
            Ok(d) => {
                for (i, s) in d.shot.iter().enumerate() {
                    if s.key.is_empty() && (s.time.is_none() || s.from.is_none() || s.look.is_none()) {
                        err.insert(format!(
                            "cutscenes/{c}.toml: [[shot]] no. {} needs time, from and look, or a flight in key",
                            i + 1
                        ));
                    }
                    if !s.key.is_empty() && s.key.iter().filter(|k| k.pos.is_some()).count() < 2 {
                        err.insert(format!(
                            "cutscenes/{c}.toml: [[shot]] no. {}: key needs at least two points with pos",
                            i + 1
                        ));
                    }
                    if s.key.windows(2).any(|w| w[1].t <= w[0].t) {
                        err.insert(format!("cutscenes/{c}.toml: [[shot]] no. {}: the times in key must ascend", i + 1));
                    }
                    if let (Some(e), Some(h)) = (&s.event, &hooks)
                        && !h.iter().flatten().any(|h| h == e)
                    {
                        err.insert(format!("cutscenes/{c}.toml: [[shot]] no. {}: no script registers the event '{e}' with story.hook(\"{e}\", …)", i + 1));
                    }
                }
                for s in d.shot.iter().flat_map(|s| &s.sound) {
                    sound(&s.name, &format!("cutscenes/{c}.toml"), &mut err);
                }
            }
            Err(e) => drop(err.insert(format!("{e:#}"))),
        }
    }
    let mats = match a.materials() {
        Ok(m) => m,
        Err(e) => {
            err.insert(format!("{e:#}"));
            vec![]
        }
    };
    // Ohne vollständige Modelle lässt sich keine Szene starten
    let models = match a
        .all_models()
        .and_then(|m| if mats.is_empty() { Ok(m) } else { a.ready(&m).map(|_| m) })
        .and_then(|m| a.load_infos(&m))
    {
        Ok(()) => true,
        Err(e) => {
            err.insert(format!("{e:#}"));
            false
        }
    };
    if models {
        for (n, i) in &a.models {
            for m in i.materials.iter().filter(|m| !mats.iter().any(|x| x.0 == **m)) {
                err.insert(format!("Model '{n}' needs material '{m}', which is missing in materials.toml"));
            }
        }
        for s in a.list("scenes", "toml") {
            if let Err(e) = a.needs(Some(&s)) {
                err.insert(format!("Scene '{s}': {e:#}"));
            }
        }
        let a = &a;
        let runs: Vec<(Vec<String>, Vec<String>)> = a
            .list("scenes", "toml")
            .par_iter()
            .map(|s| {
                let mut played = vec![];
                let mut run = || -> Result<()> {
                    let mut g = Game::new(a, s, Default::default())?;
                    for _ in 0..180 {
                        g.tick(a, step(), [1920, 1080])?;
                        played.extend(g.world.borrow_mut().audio.drain(..).filter_map(|c| match c {
                            AudioCmd::Play { name, .. } | AudioCmd::Loop { name, .. } => Some(name),
                            _ => None,
                        }));
                    }
                    Ok(())
                };
                let e = run().err().map(|e| format!("Scene '{s}': {e:#}"));
                (e.into_iter().collect(), played)
            })
            .collect();
        for (e, p) in runs {
            err.extend(e);
            p.iter().for_each(|n| sound(n, "Script", &mut err));
        }
    }
    Ok(err.into_iter().collect())
}

pub struct TestResult {
    pub bot: String,
    pub ok: bool,
    pub text: String,
    pub game_secs: f32,
    pub secs: f32,
}
impl TestResult {
    pub fn line(&self) -> String {
        format!(
            "{}  {:<16} {:6.1} s game time in {:5.1} s   {}",
            if self.ok { "OK    " } else { "FAILED" },
            self.bot,
            self.game_secs,
            self.secs,
            self.text
        )
    }
}
/// Testspieler ohne Bild, mehrere gleichzeitig. Kopfzeilen: `-- scene: name`, `-- time: Sekunden`, auch `szene` und `zeit`.
pub fn test(root: &Path, game: &str, only: Option<&str>) -> Result<Vec<TestResult>> {
    let mut a = Assets::open(root, game)?;
    let m = a.all_models()?;
    a.ready(&m)?;
    a.load_infos(&m)?;
    let bots: Vec<String> = a.list("bots", "luau").into_iter().filter(|b| only.is_none_or(|o| o == b)).collect();
    anyhow::ensure!(
        !bots.is_empty(),
        "No bot in {}{}",
        a.game.join("bots").display(),
        only.map_or(String::new(), |o| format!(" with the name '{o}'"))
    );
    let a = &a;
    bots.par_iter()
        .map(|b| {
            let t = Instant::now();
            let src = a.text(&format!("bots/{b}.luau"))?;
            let head = |k: &str| {
                src.lines().take(8).find_map(|l| {
                    l.trim()
                        .strip_prefix("--")?
                        .trim()
                        .strip_prefix(k)?
                        .trim()
                        .strip_prefix(':')
                        .map(|v| v.trim().to_string())
                })
            };
            let scene = head("scene").or_else(|| head("szene")).unwrap_or_else(|| a.info.start.clone());
            let limit: f32 = head("time").or_else(|| head("zeit")).and_then(|t| t.parse().ok()).unwrap_or(120.0);
            let mut g = Game::new(a, &scene, Default::default())?;
            g.set_bot(a, Some(b))?;
            let mut secs = 0.0;
            let (ok, text) = loop {
                if let Err(e) = g.tick(a, step(), [1920, 1080]) {
                    break (false, format!("{e:#}"));
                }
                secs += 1.0 / 60.0;
                let mut w = g.world.borrow_mut();
                w.audio.clear();
                if let Some(r) = w.store.get("_test") {
                    break (r["ok"] == json!(true), r["text"].as_str().unwrap_or("").to_string());
                }
                if secs > limit || t.elapsed() > Duration::from_secs(600) {
                    break (
                        false,
                        format!(
                            "no pass() after {limit:.0} s. State: {}",
                            w.query("")["entities"].as_array().map_or(String::new(), |e| e
                                .iter()
                                .filter(|e| e.get("animation").is_some())
                                .map(|e| e.to_string())
                                .collect::<Vec<_>>()
                                .join(" "))
                        ),
                    );
                }
            };
            let mut text = text;
            if !ok {
                let p = root.join(format!("cache/tests/{b}.replay"));
                g.replay.save(&p)?;
                text += &format!("\n        Recording: skald replay load {}", p.display());
            }
            Ok(TestResult { bot: b.clone(), ok, text, game_secs: secs, secs: t.elapsed().as_secs_f32() })
        })
        .collect()
}

/// `pictures.toml`: feste Ansichten, die sich nicht ungewollt ändern sollen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pictures {
    picture: Vec<Picture>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Picture {
    name: String,
    scene: String,
    /// Spielzeit in Sekunden
    #[serde(default)]
    at: f32,
    #[serde(default)]
    eval: String,
    cam: Option<Vec3>,
    target: Option<Vec3>,
    fov: Option<f32>,
    /// Erlaubte Abweichung in Prozent der Fläche
    #[serde(default = "two")]
    limit: f32,
    /// Höchste Zeit auf der Grafikkarte in ms, 0 = egal
    #[serde(default)]
    max_ms: f32,
    /// Oberfläche mitvergleichen
    #[serde(default)]
    ui: bool,
}
fn two() -> f32 {
    2.0
}
pub fn compare(root: &Path, game: &str, accept: bool, only: Option<&str>, validate: bool) -> Result<bool> {
    let mut e = Engine::headless(root, game, None, [1280, 720], validate)?;
    let p: Pictures = e.a.toml("pictures.toml")?;
    let gold = e.a.game.join("pictures");
    let mut good = true;
    for p in p.picture.iter().filter(|p| only.is_none_or(|o| o == p.name)) {
        let g = Game::new(&e.a, &p.scene, Default::default())?;
        e.replace(g)?;
        if !p.eval.is_empty() {
            e.game.eval(&p.eval)?;
        }
        for _ in 0..((p.at * 60.0) as u32).max(1) {
            e.tick(step())?;
            let s = std::mem::take(&mut e.game.world.borrow_mut().stamps);
            e.backlog.extend(s);
        }
        let eye = Eye { pos: p.cam, target: p.target, fov: p.fov, debug: 0 };
        if !p.ui {
            e.game.world.borrow_mut().ui.items.clear();
        }
        let img = e.settle(&eye, 40, true)?;
        let ms: f32 = measure(&mut e, &eye, 20)?.iter().map(|x| x.1).sum();
        let f = gold.join(format!("{}.png", p.name));
        // Die Prüfschicht bremst, ihre Zeiten sagen nichts
        let slow = !validate && p.max_ms > 0.0 && ms > p.max_ms;
        let note = if slow { format!(", too slow: limit {} ms", p.max_ms) } else { String::new() };
        good &= !slow;
        if accept || !f.exists() {
            img.save(&f)?;
            println!("NEW     {:<16} {ms:5.1} ms{note}", p.name);
            continue;
        }
        let old = Img::load(&f)?;
        let (d, _, map) = old.diff(&img);
        let bad = d * 100.0 > p.limit;
        good &= !bad;
        println!(
            "{}  {:<16} {:5.2} % different, {ms:5.1} ms{note}",
            if bad || slow { "FAILED" } else { "OK    " },
            p.name,
            d * 100.0
        );
        if bad {
            let o = root.join(format!("cache/compare/{}.png", p.name));
            Img::sheet(&[old, img, map], 2).save(&o)?;
            println!("        old, new, difference: {}", o.display());
        }
    }
    Ok(good)
}

/// Fertiges Spiel zusammenstellen: Programm ohne Dev-Teile, dazu nur benutzte Dateien.
pub fn build(root: &Path, game: &str, out: Option<PathBuf>) -> Result<()> {
    let t = Instant::now();
    let err = check(root, game)?;
    anyhow::ensure!(err.is_empty(), "Fix these errors first:\n{}", err.join("\n"));
    println!("Checked ({:.0} s). Building the program …", t.elapsed().as_secs_f32());
    let td = root.join("target/spiel");
    // Meldungen im Programm nennen Quelldateien. Der Name des Benutzers und seine Ordner gehen Spieler nichts an.
    // Bei mehreren Treffern gilt der letzte
    let home = std::env::home_dir().unwrap_or_default();
    let remap: Vec<_> = [(home.as_path(), "~"), (root, "skald")]
        .iter()
        .filter(|(p, _)| p.components().count() > 1)
        .map(|(p, n)| format!("--remap-path-prefix={}={n}", p.display()))
        .collect();
    let ok = std::process::Command::new("cargo")
        .args(["build", "--profile", "dist", "-p", "skald-cli", "--no-default-features", "--target-dir"])
        .arg(&td)
        .env("CARGO_ENCODED_RUSTFLAGS", remap.join("\x1f"))
        .current_dir(root)
        .status()
        .context("could not start cargo")?;
    anyhow::ensure!(ok.success(), "The program could not be built");
    let mut a = Assets::open(root, game)?;
    // Alles aufbereiten und jeden Shader übersetzen, auch wenn der Dev-Modus noch nie lief
    let gpu = boot::gpu(None, false, root)?;
    let mut r = boot::renderer(&gpu, root)?;
    let need = a.needs(None)?;
    a.upload(&mut r, &need)?;
    // Der Titel wird zum Dateinamen, manche Zeichen darf Windows dort nicht haben
    let title = a
        .info
        .title
        .replace(|c: char| c.is_control() || "<>:\"/\\|?*".contains(c), " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let title = title.trim_matches('.');
    let title = if title.is_empty() { game } else { title };
    let dist = out.unwrap_or_else(|| root.join("dist").join(title));
    if dist.exists() {
        anyhow::ensure!(
            dist.join("skald.pack").exists() || std::fs::read_dir(&dist)?.next().is_none(),
            "{} contains other files, nothing was deleted. Choose another folder with --out",
            dist.display()
        );
        std::fs::remove_dir_all(&dist)?;
    }
    let copy = |from: &Path, to: &str| -> Result<()> {
        let to = dist.join(to);
        std::fs::create_dir_all(to.parent().unwrap())?;
        std::fs::copy(from, &to).with_context(|| format!("could not copy {}", from.display()))?;
        Ok(())
    };
    let exe = format!("skald{}", std::env::consts::EXE_SUFFIX);
    copy(&td.join("dist").join(&exe), &format!("{title}{}", std::env::consts::EXE_SUFFIX))?;
    for f in shipped(&a.game) {
        copy(&f, &format!("games/{game}/{}", f.strip_prefix(&a.game)?.to_string_lossy()))?;
    }
    for f in std::fs::read_dir(root.join("shaders"))?.flatten().map(|f| f.path()) {
        copy(&f, &format!("shaders/{}", f.file_name().unwrap().to_string_lossy()))?;
    }
    for f in r.pipelines.files()? {
        copy(&f, &format!("cache/shaders/{}", f.file_name().unwrap().to_string_lossy()))?;
    }
    let ck = &a.cook;
    for m in &need.models {
        copy(&ck.mesh_files(m).1, &format!("cache/cooked/{m}.skm"))?;
    }
    for s in a.skies()? {
        copy(&ck.sky_files(&s).1, &format!("cache/cooked/{s}.sky.skt"))?;
    }
    for s in r.res.sets.keys() {
        for (i, f) in ck.set_files(s).1.iter().enumerate() {
            copy(f, &format!("cache/cooked/{s}.{i}.skt"))?;
        }
    }
    for f in ["font.skt", "blue.skt"] {
        copy(&ck.cooked.join(f), &format!("cache/cooked/{f}"))?;
    }
    let own: Vec<String> = a
        .list("scenes", "toml")
        .iter()
        .filter_map(|s| skald_core::scene::SceneDesc::load(&a, s).ok()?.height)
        .collect();
    for f in ["font.json", a.info.height.as_str(), "fire.vol"].into_iter().chain(own.iter().map(|s| s.as_str())) {
        let p = ck.source(f);
        // Ohne Höhenkarte ist der Name leer und zeigt auf den Ordner
        if p.is_file() {
            copy(&p, &format!("cache/cooked/{f}"))?;
        }
    }
    // Klänge aus dem Spiel zuletzt, sie gehen vor
    for d in [&ck.art, &ck.game] {
        for f in std::fs::read_dir(d.join("sounds")).into_iter().flatten().flatten().map(|f| f.path()) {
            copy(&f, &format!("cache/cooked/sounds/{}", f.file_name().unwrap().to_string_lossy()))?;
        }
    }
    std::fs::write(dist.join("skald.pack"), serde_json::to_vec(&json!({"game": game}))?)?;
    let mut all = vec![];
    size_of_dir(&dist, &mut all);
    all.sort();
    let sum: u64 = all.iter().map(|x| x.0).sum();
    println!(
        "Done in {:.0} s: {} ({:.2} GB, {} files)",
        t.elapsed().as_secs_f32(),
        dist.display(),
        sum as f64 / 1e9,
        all.len()
    );
    for (b, p) in all.iter().rev().take(5) {
        println!("  {:6} MB  {}", b >> 20, p.strip_prefix(&dist).unwrap_or(p).display());
    }
    Ok(())
}
fn size_of_dir(d: &Path, out: &mut Vec<(u64, PathBuf)>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            size_of_dir(&p, out);
        } else {
            out.push((e.metadata().map_or(0, |m| m.len()), p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ships_subfolders_but_no_bots() {
        let g = std::env::temp_dir().join("skald_shipped_test");
        std::fs::remove_dir_all(&g).ok();
        for f in [
            "game.toml",
            "pictures.toml",
            "scripts/a.luau",
            "scripts/ui/hud.luau",
            "dialoge/dorf/x.toml",
            "bots/b.luau",
            "pictures/p.png",
            "models/m.skraw",
        ] {
            std::fs::create_dir_all(g.join(f).parent().unwrap()).unwrap();
            std::fs::write(g.join(f), "").unwrap();
        }
        let have: BTreeSet<_> =
            shipped(&g).iter().map(|p| p.strip_prefix(&g).unwrap().to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(
            have,
            ["game.toml", "scripts/a.luau", "scripts/ui/hud.luau", "dialoge/dorf/x.toml"].map(String::from).into()
        );
    }
    #[test]
    fn docs_by_topic_and_word() {
        assert!(docs(None).unwrap().starts_with("# Getting started"));
        assert_eq!(docs(Some("skripte")).unwrap(), docs(Some("scripting")).unwrap());
        assert!(docs(Some("commands")).unwrap().contains("skald variants"));
        assert!(docs(Some("sun_angle")).unwrap().starts_with("scene-format: "));
        assert!(docs(Some("nosuchword")).is_err());
    }
    #[test]
    fn finds_hook_names() {
        assert_eq!(hooks("story.hook(\"eis\", f)\nS.hook( 'tor', g)").unwrap(), ["eis", "tor"]);
        assert!(hooks("for n, f in alle do story.hook(n, f) end").is_none());
    }
}

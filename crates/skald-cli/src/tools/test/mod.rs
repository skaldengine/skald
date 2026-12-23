//! `skald test`: Testspieler ohne Bild, mehrere gleichzeitig.
//! Kopfzeilen im Skript: `-- scene: name`, `-- time: Sekunden`, auch `szene` und `zeit`. Mit `-- sound: true` wird der
//! Ton mitgerechnet, und der Testspieler kann ihn ausmessen (`audio:measure`).
//! Jeder Schritt wird gemessen und mit `budget.toml` verglichen.
mod cost;
mod crew;

use crate::{engine::idle, perf::limits};
use anyhow::Result;
use cost::{Cost, Spent, too_much};
use crew::Seat;
use serde_json::json;
use skald_core::{assets::Assets, audio::Audio, script::Game, world::World};
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub struct TestResult {
    pub bot: String,
    pub ok: bool,
    pub text: String,
    pub game_secs: f32,
    pub secs: f32,
    /// Was ein Schritt kostete, je Szene
    spent: Vec<Spent>,
}
impl TestResult {
    pub fn line(&self) -> String {
        let steps: usize = self.spent.iter().map(|s| s.steps).sum();
        let ms: f32 = self.spent.iter().map(|s| s.got.values["step_ms"] * s.steps as f32).sum();
        let cost = if steps > 0 { format!("{:5.2} ms a step", ms / steps as f32) } else { " ".repeat(14) };
        format!(
            "{}  {:<16} {:6.1} s game time in {:5.1} s {cost}   {}",
            if self.ok { "OK    " } else { "FAILED" },
            self.bot,
            self.game_secs,
            self.secs,
            self.text
        )
    }
}
/// Welche Testspieler, wie viele zugleich
#[derive(Default)]
pub struct TestOpts<'a> {
    pub bot: Option<&'a str>,
    /// Höchstens so viele gleichzeitig, sonst so viele, wie der Prozessor Kerne und der Rechner Speicher hat
    pub jobs: Option<usize>,
}
/// `said` erfährt jedes Urteil, sobald es feststeht
pub fn test(root: &Path, game: &str, o: TestOpts, said: impl Fn(&TestResult) + Sync) -> Result<Vec<TestResult>> {
    let mut a = Assets::open(root, game)?;
    let table = limits(&a)?;
    let m = a.all_models()?;
    a.ready(&m)?;
    a.load_infos(&m)?;
    let bots: Vec<String> = a.list("bots", "luau").into_iter().filter(|b| o.bot.is_none_or(|o| o == b)).collect();
    anyhow::ensure!(
        !bots.is_empty(),
        "No bot in {}{}",
        a.game.join("bots").display(),
        o.bot.map_or(String::new(), |o| format!(" with the name '{o}'"))
    );
    let a = &a;
    let jobs = o.jobs.unwrap_or(rayon::current_num_threads());
    // Wer über einer Grenze liegt, bekommt sein Urteil erst, wenn er allein gelaufen ist
    let slow = |r: &TestResult| r.ok && !too_much(&table, &r.spent).is_empty();
    let all = crew::all(&bots, jobs, |b, seat| {
        let r = play(root, a, b, seat)?;
        if jobs == 1 || !slow(&r) {
            said(&r);
        }
        Ok(r)
    });
    let mut all: Vec<TestResult> = all.into_iter().collect::<Result<_>>()?;
    for r in all.iter_mut().filter(|r| slow(r)) {
        if jobs > 1 {
            let again = crew::all(std::slice::from_ref(&r.bot), 1, |b, seat| play(root, a, b, seat));
            *r = again.into_iter().next().expect("one bot, one result")?;
        }
        let bad = too_much(&table, &r.spent);
        if r.ok && !bad.is_empty() {
            r.ok = false;
            r.text = format!("over the limits in budget.toml. {}", bad.join(". "));
        }
        if jobs > 1 || !r.ok {
            said(r);
        }
    }
    cost::remember(root, game, all.iter().map(|r| (&r.bot[..], &r.spent[..])));
    Ok(all)
}
/// Ein Testspieler bis zu seinem Urteil. Wer scheitert, hinterlässt eine Aufzeichnung.
fn play(root: &Path, a: &Assets, bot: &str, seat: &mut Seat) -> Result<TestResult> {
    let t = Instant::now();
    let src = a.text(&format!("bots/{bot}.luau"))?;
    let scene = scene(&src).unwrap_or_else(|| a.info.start.clone());
    let limit: f32 = head(&src, "time").or_else(|| head(&src, "zeit")).and_then(|t| t.parse().ok()).unwrap_or(120.0);
    // Jeder mit eigenen Spielständen, sonst setzt einer das Spiel des anderen fort
    let mut a = a.clone();
    a.saves = Default::default();
    let a = &a;
    let mut g = Game::new(a, &scene, Default::default())?;
    g.set_bot(a, Some(bot))?;
    seat.loaded();
    let sound = head(&src, "sound").is_some_and(|s| s == "true");
    let mut audio = if sound { Some(Audio::tape(&a.sounds())?) } else { None };
    let (mut secs, mut cost) = (0.0, Cost::default());
    let (ok, mut text) = loop {
        let scene = g.world.borrow().scene_name.clone();
        if let Err(e) = cost.step(&scene, || g.tick(a, idle(), [1920, 1080])) {
            break (false, format!("{e:#}"));
        }
        secs += 1.0 / 60.0;
        let mut w = g.world.borrow_mut();
        if let Some(x) = &mut audio {
            x.update(&mut w);
            w.tape.get_or_insert_default().add(&x.record(idle().dt));
        }
        w.audio.clear();
        if let Some(r) = w.store.get("_test") {
            break (r["ok"] == json!(true), r["text"].as_str().unwrap_or("").to_string());
        }
        if secs > limit || t.elapsed() > Duration::from_secs(600) {
            break (false, format!("no pass() after {limit:.0} s. State: {}", figures(&w)));
        }
    };
    if !ok {
        let p = root.join(format!("cache/tests/{bot}.replay"));
        g.replay.save(&p)?;
        text += &format!("\n        Recording: skald replay load {}", p.display());
    }
    Ok(TestResult { bot: bot.into(), ok, text, game_secs: secs, secs: t.elapsed().as_secs_f32(), spent: cost.spent() })
}
/// Szene, in der ein Testspieler anfangen will
pub fn scene(src: &str) -> Option<String> {
    head(src, "scene").or_else(|| head(src, "szene"))
}
/// Dasselbe für einen Testspieler des Spiels
pub fn bot_scene(root: &Path, game: &str, bot: &str) -> Option<String> {
    scene(&std::fs::read_to_string(root.join(format!("games/{game}/bots/{bot}.luau"))).ok()?)
}
/// Angabe aus den ersten Kommentarzeilen
fn head(src: &str, key: &str) -> Option<String> {
    src.lines().take(8).find_map(|l| {
        let v = l.trim().strip_prefix("--")?.trim().strip_prefix(key)?.trim().strip_prefix(':')?;
        Some(v.trim().to_string())
    })
}
/// Zustand aller Figuren, damit man sieht, woran es hing
fn figures(w: &World) -> String {
    let all = w.query("");
    let e = all["entities"].as_array().map_or(&[][..], |e| e);
    e.iter().filter(|e| e.get("animation").is_some()).map(|e| e.to_string()).collect::<Vec<_>>().join(" ")
}

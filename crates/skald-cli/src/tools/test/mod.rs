mod cost;
#[cfg(test)]
mod tests;

use super::crew::{self, Seat};
use crate::{
    engine::idle,
    net::Weather,
    perf::limits,
    record::{file, steps::Steps},
};
use anyhow::Result;
use cost::{Cost, Spent, too_much};
use serde_json::json;
use skald_core::files::Workspace;
use skald_core::{
    assets::Assets,
    audio::Audio,
    net::{Member, Party, PartyOpts},
    script::Game,
    world::World,
};
use std::time::{Duration, Instant};

pub struct TestResult {
    pub bot: String,
    pub ok: bool,
    pub text: String,
    pub game_secs: f32,
    pub secs: f32,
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
#[derive(Default)]
pub struct TestOpts<'a> {
    pub bot: Option<&'a str>,
    pub jobs: Option<usize>,
    pub record: bool,
}
pub fn test(root: &Workspace, game: &str, o: TestOpts, said: impl Fn(&TestResult) + Sync) -> Result<Vec<TestResult>> {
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
    let jobs = o.jobs.unwrap_or_else(crew::usual);
    let slow = |r: &TestResult| r.ok && !too_much(&table, &r.spent).is_empty();
    let all = crew::all(&bots, jobs, |b, seat| {
        let r = play(root, a, b, seat, o.record)?;
        if jobs == 1 || !slow(&r) {
            said(&r);
        }
        Ok(r)
    });
    let mut all: Vec<TestResult> = all.into_iter().collect::<Result<_>>()?;
    for r in all.iter_mut().filter(|r| slow(r)) {
        if jobs > 1 {
            let again = crew::all(std::slice::from_ref(&r.bot), 1, |b, seat| play(root, a, b, seat, o.record));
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
fn play(root: &Workspace, a: &Assets, bot: &str, seat: &mut Seat, record: bool) -> Result<TestResult> {
    let t = Instant::now();
    let src = a.text(&format!("bots/{bot}.luau"))?;
    let scene = scene(&src).unwrap_or_else(|| a.info.start.clone());
    let limit: f32 = head(&src, "time").and_then(|t| t.parse().ok()).unwrap_or(120.0);
    let mut a = a.clone();
    (a.saves, a.trials) = Default::default();
    let a = &a;
    if let Some(n) = head(&src, "net") {
        let (ok, text, game_secs) = together(a, bot, scene, limit, &n, seat)?;
        let secs = t.elapsed().as_secs_f32();
        return Ok(TestResult { bot: bot.into(), ok, text, game_secs, secs, spent: vec![] });
    }
    let mut g = Game::new(a, &scene, Default::default())?;
    g.set_bot(a, Some(bot))?;
    seat.loaded();
    skald_work::serial(true);
    g.world.borrow_mut().figures.clock = skald_work::Clock::Cpu;
    let sound = head(&src, "sound").is_some_and(|s| s == "true");
    let mut audio = if sound { Some(Audio::tape(&a.sounds())?) } else { None };
    let (mut secs, mut cost) = (0.0, Cost::default());
    let mut steps = record.then(Steps::default);
    let (ok, mut text) = loop {
        let scene = g.world.borrow().scene_name.clone();
        if let Err(e) = cost.step(&scene, || g.tick(a, idle(), [1920, 1080])) {
            break (false, format!("{e:#}"));
        }
        if let Some(s) = &mut steps {
            s.note(&g, secs, cost.last());
        }
        if let Some(e) = g.script.faults().first() {
            break (false, e.clone());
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
    if let Some(s) = &steps {
        let to = file::place(root, a.name(), &format!("test-{bot}"));
        file::write(&to, &s.recording(a.name()))?;
        text += &format!("\n        {} slow steps: skald perf stutters --file {}", s.found(), to.display());
    }
    let f = g.world.borrow().figures;
    let per = |s: f64| s * 1000.0 / f64::from(f.frames.max(1));
    if per(f.pose) > 0.2 {
        text += &format!(
            "\n        Characters per frame on one core: {:.2} ms walking, {:.2} ms posing, {:.0} of {:.0} new poses",
            per(f.walk),
            per(f.pose),
            per(f64::from(f.posed)) / 1000.0,
            per(f64::from(f.all)) / 1000.0
        );
    }
    Ok(TestResult { bot: bot.into(), ok, text, game_secs: secs, secs: t.elapsed().as_secs_f32(), spent: cost.spent() })
}
fn together(
    a: &Assets,
    bot: &str,
    scene: String,
    limit: f32,
    net: &str,
    seat: &mut Seat,
) -> Result<(bool, String, f32)> {
    let w = Weather::parse(net)?;
    let (players, bot) = (w.players, Some(bot.into()));
    let (quality, seed) = (w.quality(), w.seed);
    let o = PartyOpts { scene, players, watchers: 0, quality, seed, bot, relay: false, world: None };
    let mut p = Party::new(a, &o)?;
    seat.loaded();
    let word = |m: &Member| {
        let t = m.word.as_ref()?;
        Some((t["ok"] == json!(true), t["text"].as_str().unwrap_or("").to_string()))
    };
    loop {
        let secs = p.seconds();
        if let Err(e) = p.step(a) {
            return Ok((false, format!("{e:#}"), secs));
        }
        let all: Vec<_> = p.guests.iter().map(word).chain([word(&p.host)]).collect();
        let who = |k: usize| if k == w.players { "server".into() } else { format!("player {}", k + 1) };
        if let Some((k, Some((_, t)))) = all.iter().enumerate().find(|x| x.1.as_ref().is_some_and(|r| !r.0)) {
            return Ok((false, format!("{}: {t}", who(k)), secs));
        }
        if all[..w.players].iter().all(Option::is_some) {
            let text = all.into_iter().flatten().next().map(|r| r.1).unwrap_or_default();
            return Ok((true, format!("{text} ({} players)", w.players), secs));
        }
        if let Some(why) = p.lost() {
            return Ok((false, why, secs));
        }
        if secs > limit {
            let state = |k: usize| p.guests[k].game.net.as_ref().map_or(String::new(), |n| n.borrow().shared());
            let late = (0..w.players).filter(|k| all[*k].is_none()).map(|k| format!("{} ({})", who(k), state(k)));
            let late: Vec<_> = late.collect();
            return Ok((false, format!("no pass() after {limit:.0} s from {}", late.join(", ")), secs));
        }
    }
}
pub fn scene(src: &str) -> Option<String> {
    head(src, "scene")
}
pub fn bot_scene(root: &Workspace, game: &str, bot: &str) -> Option<String> {
    scene(&std::fs::read_to_string(root.game(game).join(format!("bots/{bot}.luau"))).ok()?)
}
fn head(src: &str, key: &str) -> Option<String> {
    src.lines().take(8).find_map(|l| {
        let v = l.trim().strip_prefix("--")?.trim().strip_prefix(key)?.trim().strip_prefix(':')?;
        Some(v.trim().to_string())
    })
}
fn figures(w: &World) -> String {
    let all = w.query("");
    let e = all["entities"].as_array().map_or(&[][..], |e| e);
    e.iter().filter(|e| e.get("animation").is_some()).map(|e| e.to_string()).collect::<Vec<_>>().join(" ")
}

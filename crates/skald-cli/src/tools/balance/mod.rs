//! `skald balance`: Testspieler gegeneinander, viele Welten gleichzeitig und ohne Bild. Wer gewinnt womit, wie schnell?
//! Die Kämpfe selbst stehen in `skald/match/trials`, hier werden sie verteilt, gezählt und beurteilt.
mod count;
mod plan;
mod print;

use super::side_by_side;
use crate::engine::idle;
use anyhow::{Context, Result, anyhow, bail, ensure};
use count::Sum;
use plan::{Change, Plan};
use serde_json::{Map, Value, json};
use skald_core::{assets::Assets, files::Workspace, script::Game};
use std::time::Instant;

#[derive(clap::Args)]
pub struct Opts {
    /// Name of a file in balance/. Without it: all of them
    pub plan: Option<String>,
    /// Rounds per pair and distance, instead of the number in the file
    #[arg(long)]
    pub rounds: Option<usize>,
    /// Only with these weapons, separated by commas
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
    /// Try other values without touching the file: smg.damage=19,20,21 or smg.spread.aim=0.3
    #[arg(long)]
    pub weapon: Option<String>,
    /// Only from the files, without a fight: seconds to win at several distances if every shot hits
    #[arg(long)]
    pub table: bool,
    /// Another starting number for chance
    #[arg(long, default_value_t = 1)]
    pub seed: u64,
    #[arg(long)]
    pub json: bool,
}

/// Ergebnis eines Auftrags
pub struct Report {
    pub name: String,
    pub text: String,
    pub data: Value,
    /// Was außerhalb der Wünsche liegt
    pub wrong: Vec<String>,
    pub secs: f32,
}

pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<()> {
    let a = open(root, game)?;
    if o.table {
        let t = table(&a, o)?;
        println!("{}", if o.json { serde_json::to_string_pretty(&t)? } else { print::table(&t) });
        return Ok(());
    }
    let names = plans(&a, o.plan.as_deref())?;
    let (mut wrong, mut all) = (vec![], vec![]);
    for n in names {
        let p = Plan::read(&a, &n, o)?;
        let changes = o.weapon.as_deref().map_or(Ok(vec![None]), |w| Change::parse(w).map(wrap))?;
        for c in changes {
            let r = play(&a, &p, c.as_ref(), o.seed)?;
            if o.json {
                all.push(r.data);
            } else {
                println!("{}", r.text);
            }
            wrong.extend(r.wrong);
        }
    }
    if o.json {
        println!("{}", serde_json::to_string_pretty(&all)?);
    }
    ensure!(wrong.is_empty(), "Outside of what the plan wishes:\n  {}", wrong.join("\n  "));
    Ok(())
}
fn wrap(c: Vec<Change>) -> Vec<Option<Change>> {
    c.into_iter().map(Some).collect()
}
/// Für `skald test`: alle Pläne, jeder ein Ergebnis
pub fn all(root: &Workspace, game: &str) -> Result<Vec<Report>> {
    let a = open(root, game)?;
    let o = Opts { plan: None, rounds: None, only: vec![], weapon: None, table: false, seed: 1, json: false };
    a.list("balance", "toml").iter().map(|n| play(&a, &Plan::read(&a, n, &o)?, None, 1)).collect()
}
fn open(root: &Workspace, game: &str) -> Result<Assets> {
    let mut a = Assets::open(root, game)?;
    let m = a.all_models()?;
    a.ready(&m)?;
    a.load_infos(&m)?;
    a.saves = Default::default();
    Ok(a)
}
fn plans(a: &Assets, only: Option<&str>) -> Result<Vec<String>> {
    let all = a.list("balance", "toml");
    ensure!(!all.is_empty(), "No plan in {}. See: skald docs matches", a.game.join("balance").display());
    match only {
        None => Ok(all),
        Some(n) if all.iter().any(|x| x == n) => Ok(vec![n.into()]),
        Some(n) => bail!("balance/{n}.toml is missing. There are: {}", all.join(", ")),
    }
}

/// Auf so viele Welten verteilen sich die Runden
const WORLDS: usize = 12;
/// Eine Welt mit einem Auftrag, bis sie fertig ist
fn world(a: &Assets, scene: &str, task: Value, seed: u64) -> Result<(Value, f32)> {
    let store = Map::from_iter([("trial".to_string(), task)]);
    let mut g = Game::drill(a, scene, "skald/match/trials", store, seed)?;
    let mut secs = 0.0;
    loop {
        g.tick(a, idle(), [1920, 1080])?;
        secs += 1.0 / 60.0;
        let mut w = g.world.borrow_mut();
        w.audio.clear();
        if w.store.get("finished").is_some() {
            return Ok((w.store.get("result").cloned().unwrap_or_default(), secs));
        }
        ensure!(secs < 36000.0, "a world did not finish within ten hours of game time");
    }
}
fn play(a: &Assets, p: &Plan, c: Option<&Change>, seed: u64) -> Result<Report> {
    let t = Instant::now();
    // Immer gleich viele Welten, sonst hinge das Ergebnis vom Rechner ab
    let worlds = WORLDS.min(if p.duels() { p.rounds.div_ceil(2) } else { p.rounds }).max(1);
    let jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
    // Die Runden gerecht verteilt
    let shares: Vec<_> = (0..worlds).map(|k| (k, p.rounds / worlds + usize::from(k < p.rounds % worlds))).collect();
    let parts: Vec<_> =
        side_by_side::each(&shares, jobs, |(k, n)| world(a, &p.scene, p.task(*n, c), seed * 1000 + *k as u64))
            .into_iter()
            .collect::<Result<_>>()
            .with_context(|| format!("balance/{}.toml", p.name))?;
    let mut sum = Sum::default();
    let mut played = 0.0;
    for (r, s) in parts {
        sum.add(&r).ok_or_else(|| anyhow!("balance/{}.toml: a world returned no result", p.name))?;
        played += s;
    }
    let wrong = sum.judge(p);
    let secs = t.elapsed().as_secs_f32();
    let label = c.map_or(String::new(), |c| format!("  {c}"));
    let text = print::report(p, &sum, &label, played, secs, &wrong);
    let mut data = sum.data(p);
    data["plan"] = json!(p.name);
    data["change"] = json!(c.map(|c| c.to_string()));
    data["wrong"] = json!(wrong);
    Ok(Report { name: p.name.clone(), text, data, wrong, secs })
}
fn table(a: &Assets, o: &Opts) -> Result<Value> {
    let scene = a.info.start.clone();
    let changes = o.weapon.as_deref().map_or(Ok(vec![]), Change::parse)?;
    let change: Vec<_> = changes.first().map(Change::task).into_iter().collect();
    Ok(world(a, &scene, json!({ "table": true, "change": change }), 1)?.0)
}

//! `skald sim`: Simulationen ohne Bild laufen lassen, Werte ausprobieren, Zeiten messen. `ask`, `why` und `plan`
//! fragen das laufende Spiel, siehe `commands/sim.rs`.
mod bake;
mod balance;
mod bench;
mod books;
pub mod run;
mod table;

use crate::client;
use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use serde::Deserialize;
use serde_json::{Map, Value};
use skald_core::{assets::Assets, files::Workspace, sim};
use skald_sim::{Land, Sim, SimDesc};
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum Cmd {
    /// Let a simulation run without graphics and print its numbers over time
    Run(run::Opts),
    /// Try combinations of values on all cores: when does it tip over, and what went first?
    Balance(balance::Opts),
    /// Time per step and system
    Bench(bench::Opts),
    /// Every rule with what it costs and how many rows it touched
    Rules(bench::Opts),
    /// Ask the running dev mode: "mean(people, mood)", or a kind and a condition for a list
    Ask {
        what: String,
        /// Condition, for example "food < 0.2"
        when: Option<String>,
    },
    /// Ask the running dev mode what is stuck and what would help, or one thing why it does what it does
    Why { id: Option<String> },
    /// Write the streets, buildings and zones of the running town, or the parts of the factory, as [[start.…]] tables
    Plan { file: String },
    /// Turn a character into still poses that thousands of people can wear
    Bake(bake::Opts),
}
/// Was gilt, bevor es losgeht
#[derive(Args, Deserialize, Clone, Default)]
#[serde(default)]
pub struct World {
    /// Name of the file in sims/ without its ending. Default: the one of the start scene, or the only one
    name: Option<String>,
    /// Change a value for this run, for example param.rain=0.2. May be repeated
    #[arg(long, value_name = "KEY=VALUE")]
    set: Vec<String>,
    /// Same number, same run
    #[arg(long)]
    seed: Option<u64>,
}
/// Bereit zum Bauen
struct Ready {
    name: String,
    files: Vec<(String, String)>,
    sets: Vec<(String, String)>,
    land: Box<dyn Land>,
    seed: u64,
}
impl World {
    fn open(&self, root: &Workspace, game: &str) -> Result<Ready> {
        let a = Assets::open(root, game)?;
        let name = self.name.clone().map_or_else(|| sim::usual(&a), Ok)?;
        let sets = self.set.iter().map(|s| pair(s)).collect::<Result<_>>()?;
        Ok(Ready {
            files: sim::files(&a, &name)?,
            land: sim::land(&a, &name)?,
            sets,
            name,
            seed: self.seed.unwrap_or(1),
        })
    }
}
impl Ready {
    fn sim(&self) -> Result<Sim> {
        Sim::new(SimDesc::read(&self.files, &self.sets)?, &*self.land, self.seed)
    }
    /// Weiter, wo dieser Spielstand aufhört
    fn resume(&self, p: &Path) -> Result<Sim> {
        let b = std::fs::read(p).with_context(|| format!("{} cannot be read", p.display()))?;
        let s = Sim::load(SimDesc::read(&self.files, &self.sets)?, &*self.land, &b);
        s.with_context(|| format!("{} cannot be used", p.display()))
    }
}
fn pair(s: &str) -> Result<(String, String)> {
    let (k, v) = s.split_once('=').with_context(|| format!("'{s}': expected KEY=VALUE, for example param.rain=0.2"))?;
    Ok((k.trim().into(), v.trim().into()))
}
/// Wie lange: Jahre, Tage oder Schritte
#[derive(Args, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Time {
    #[arg(long)]
    years: Option<f32>,
    #[arg(long)]
    days: Option<f32>,
    #[arg(long)]
    ticks: Option<u32>,
}
impl Time {
    /// In Schritten
    fn steps(&self, s: &SimDesc, usual: f32) -> u32 {
        let t = s.time();
        let day = t.day / t.tick;
        let days = self.years.map(|y| y * t.year).or(self.days).unwrap_or(usual);
        self.ticks.unwrap_or((days * day).round() as u32).max(1)
    }
}
pub fn run(root: &Workspace, game: &str, c: Cmd) -> Result<()> {
    let live = |w: &[&str]| {
        let w: Vec<String> = std::iter::once("sim").chain(w.iter().copied()).map(String::from).collect();
        client::call(root, Some(game), &w)
    };
    match c {
        Cmd::Run(o) => run::run(root, game, &o).map(|t| print!("{t}")),
        Cmd::Balance(o) => balance::run(root, game, &o).map(|t| print!("{t}")),
        Cmd::Bench(o) => bench::bench(root, game, &o).map(|t| print!("{t}")),
        Cmd::Rules(o) => bench::all_rules(root, game, &o).map(|t| print!("{t}")),
        Cmd::Ask { what, when: Some(w) } => live(&["ask", &what, &w]),
        Cmd::Ask { what, when: None } => live(&["ask", &what]),
        Cmd::Why { id: Some(id) } => live(&["why", &id]),
        Cmd::Why { id: None } => live(&["why"]),
        Cmd::Plan { file } => live(&["plan", &file]),
        Cmd::Bake(o) => bake::run(root, game, &o).map(|t| print!("{t}")),
    }
}
/// Dasselbe für MCP: `do` ist run oder balance
pub fn call(root: &Workspace, game: &str, mut a: Map<String, Value>) -> Result<Value> {
    let what = a.remove("do");
    let v = Value::Object(a);
    let t = match what.as_ref().and_then(Value::as_str) {
        Some("balance") => balance::run(root, game, &serde_json::from_value(v)?)?,
        Some("bench") => bench::bench(root, game, &serde_json::from_value(v)?)?,
        _ => run::run(root, game, &serde_json::from_value(v)?)?,
    };
    Ok(Value::String(t))
}
/// Pfad von der Kommandozeile, Ordner davor entstehen
fn write(p: &PathBuf, d: &[u8]) -> Result<()> {
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(p, d).with_context(|| format!("cannot write {}", p.display()))
}

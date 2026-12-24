//! `skald sim run`: einmal laufen lassen und zeigen, wie es ging.
use super::{Time, World, books, table, write};
use anyhow::{Context, Result};
use clap::Args;
use serde::Deserialize;
use serde_json::{Map, json};
use skald_core::files::Workspace;
use skald_sim::{
    Sim,
    trial::{stuck, tip},
};
use std::{fmt::Write, path::PathBuf, time::Instant};

#[derive(Args, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Opts {
    #[command(flatten)]
    #[serde(flatten)]
    world: World,
    #[command(flatten)]
    #[serde(flatten)]
    time: Time,
    /// Numbers to print, for example people,price.bread or price.*
    #[arg(long, value_delimiter = ',')]
    show: Vec<String>,
    /// Rows of the table
    #[arg(long, default_value_t = 20)]
    rows: usize,
    /// Every hour of every number into this file
    #[arg(long)]
    csv: Option<PathBuf>,
    /// The numbers as JSON instead of a table
    #[arg(long)]
    json: bool,
    /// Check that no money and no goods appear or vanish
    #[arg(long)]
    books: bool,
    /// Go on from a file that --save wrote, also with an older version of the game. Says what was lost
    #[arg(long)]
    from: Option<PathBuf>,
    /// Keep the state at the end in this file
    #[arg(long)]
    save: Option<PathBuf>,
    /// Write what is built at the end, the streets, buildings and zones or the parts, as [[start.…]] tables
    #[arg(long)]
    plan: Option<PathBuf>,
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<String> {
    let r = o.world.open(root, game)?;
    let mut s = match &o.from {
        Some(p) => r.resume(p)?,
        None => r.sim()?,
    };
    let lost = std::mem::take(&mut s.lost);
    let n = o.time.steps(&s.desc, 5.0);
    let t = Instant::now();
    let mut seen = std::collections::BTreeMap::<(String, String), u64>::new();
    for _ in 0..n {
        s.step();
        for e in s.events.drain(..) {
            *seen.entry((s.stage.tables[e.table].name.clone(), e.name)).or_default() += e.count as u64;
        }
    }
    let secs = t.elapsed().as_secs_f32();
    let rows = if o.rows == 0 { 20 } else { o.rows };
    let cols = table::columns(&s, &o.show)?;
    if let Some(p) = &o.csv {
        let all: Vec<String> = s.series.names().cloned().collect();
        write(p, table::csv(&s, &all).as_bytes())?;
    }
    if let Some(p) = &o.save {
        write(p, &s.save()?)?;
    }
    if let Some(p) = &o.plan {
        write(p, plan(&s)?.as_bytes())?;
    }
    let tipped = tip(&s);
    if o.json {
        let all: Map<_, _> = cols.iter().map(|c| (c.clone(), json!(s.series.get(c)))).collect();
        let events: Map<_, _> = seen.iter().map(|((k, n), c)| (format!("{k}.{n}"), json!(c))).collect();
        let v = json!({
            "stuck": stuck(&s),
            "simulation": r.name, "days": s.clock.day(), "hours_per_value": s.series.hours(), "series": all,
            "lost": lost, "events": events, "ms_per_tick": secs * 1000.0 / n as f32, "tip": tipped.map(|t| words(&t)),
        });
        return Ok(format!("{v}\n"));
    }
    let mut out = table::table(&s, &cols, rows);
    let days = n as f32 * s.stage.tick / s.desc.time().day;
    let _ = writeln!(
        out,
        "\n{days:.1} days in {secs:.1} s, {:.3} ms per step of {} s",
        secs * 1000.0 / n as f32,
        s.stage.tick
    );
    for what in &lost {
        let _ = writeln!(out, "The save loses {what}");
    }
    if !seen.is_empty() {
        let all: Vec<_> = seen.iter().map(|((k, n), c)| format!("{k} {n} {c}")).collect();
        let _ = writeln!(out, "Events: {}", all.join(", "));
    }
    if let Some(t) = &s.town {
        let all: Vec<_> = t.kinds(&s.stage).iter().map(|(n, k)| format!("{n} {k}")).collect();
        let _ = writeln!(out, "Buildings: {}", all.join(", "));
    }
    if let Some(f) = &s.factory {
        let all: Vec<_> = f.kinds(&s.stage).iter().map(|(n, k)| format!("{n} {k}")).collect();
        let _ = writeln!(out, "Parts: {}\n\n{}", all.join(", "), table::goods(&s));
    }
    if let Some(t) = tipped {
        let _ = writeln!(out, "{}", words(&t));
    }
    let _ = writeln!(out, "{}", stuck(&s).unwrap_or_else(|| "Nothing is stuck".into()));
    if o.books {
        out += &books::books(&s)?;
    }
    Ok(out)
}
/// Was gebaut ist, wieder als Text
pub fn plan(s: &Sim) -> Result<String> {
    let town = s.town.as_ref().map(|t| t.plan(&s.stage));
    let factory = || s.factory.as_ref().map(|f| f.plan(&s.stage));
    town.or_else(factory).context("this simulation has neither a town nor a factory")
}
/// Was kippte und was davor geschah, in einem Satz
pub fn words(t: &skald_sim::trial::Tip) -> String {
    let first: Vec<_> = t
        .first
        .iter()
        .map(|(d, n, a, b)| format!("day {d:.1} {n} {} → {}", table::number(*a), table::number(*b)))
        .collect();
    let before = if first.is_empty() { String::new() } else { format!(" Before that: {}", first.join(", ")) };
    format!("Tips over on day {:.1}: {} falls below half.{before}", t.day, t.what)
}

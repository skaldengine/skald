mod aim;
mod cover;
mod detect;
mod fight;
mod finding;
mod ground;
mod hands;
mod leap;
mod page;
mod picture;
mod plan;
mod player;
mod pointer;
mod report;
mod run;
mod sight;
mod style;
#[cfg(test)]
mod tests;
mod way;

use super::crew::{self, Seat};
use anyhow::{Context, Result, ensure};
use plan::Plan;
use report::All;
use run::{Order, Run};
use serde_json::{Value, json};
use skald_core::assets::Assets;
use skald_core::files::Workspace;
use skald_core::scene::SceneDesc;
use std::{collections::BTreeSet, path::Path, time::Instant};

const WAVE: usize = 8;

#[derive(clap::Args, Clone)]
pub struct Opts {
    #[arg(long, default_value_t = 10, help = "Number of runs")]
    runs: usize,
    #[arg(long, value_delimiter = ',', help = "Styles that take turns: careful, rushing, exploring, clumsy, lost")]
    styles: Vec<String>,
    #[arg(long, default_value_t = 600.0, help = "Longest run in seconds of game time")]
    time: f32,
    #[arg(long, default_value_t = 1, help = "First seed. The same seed gives the same runs")]
    seed: u64,
    #[arg(long, help = "Scene to start in, default is the start scene of the game")]
    scene: Option<String>,
    #[arg(
        long,
        value_name = "NAME=VALUES",
        help = "Play every style with different values, for example boss.hp=0.8,1,1.2. Names are in [vary] of playtest.toml"
    )]
    vary: Option<String>,
    #[arg(long, default_value_t = 8, help = "Runs at the same time")]
    threads: usize,
    #[arg(long, default_value_t = 12, help = "Pictures of the most important findings. 0 needs no graphics card")]
    pictures: usize,
}

impl Opts {
    pub fn from_json(v: &serde_json::Map<String, Value>) -> Result<Self> {
        #[derive(clap::Parser)]
        struct Line {
            #[command(flatten)]
            opts: Opts,
        }
        let one =
            |(k, v): (&String, &Value)| [format!("--{k}"), v.as_str().map_or_else(|| v.to_string(), String::from)];
        let line = std::iter::once("playtest".to_string()).chain(v.iter().filter(|a| !a.1.is_null()).flat_map(one));
        Ok(<Line as clap::Parser>::try_parse_from(line)?.opts)
    }
}
fn variants(o: &Opts, plan: &Plan) -> Result<Vec<(String, Option<String>)>> {
    let Some(v) = &o.vary else { return Ok(vec![(String::new(), None)]) };
    let (name, values) = v.split_once('=').context("--vary: expected NAME=VALUES, for example boss.hp=0.8,1,1.2")?;
    let code = plan.vary.get(name).with_context(|| {
        format!(
            "--vary: '{name}' is not in [vary] of playtest.toml. Available: {:?}",
            plan.vary.keys().collect::<Vec<_>>()
        )
    })?;
    let one = |x: &str| {
        let x: f32 = x.trim().parse().with_context(|| format!("--vary: '{x}' is not a number"))?;
        Ok((
            format!("{name}={x}"),
            Some(format!(
                "if __varied == nil and (function()\nlocal x = {x}\n{code}\nend)() then __varied = true return true end"
            )),
        ))
    };
    values.split(',').map(one).collect()
}
pub fn playtest(root: &Workspace, game: &str, o: &Opts) -> Result<Value> {
    let begun = Instant::now();
    ensure!(o.runs > 0, "--runs must be at least 1");
    let mut a = Assets::open(root, game)?;
    let scene = o.scene.clone().unwrap_or_else(|| a.info.start.clone());
    ensure!(
        !SceneDesc::head(&a, &scene)?.is_flat(),
        "The players of the playtest walk on 3D ground, and '{scene}' is a 2D scene. Test it with a bot instead, \
         see skald docs testing"
    );
    let m = a.all_models()?;
    a.ready(&m)?;
    a.load_infos(&m)?;
    let (plan, styles) = (Plan::load(&a)?, style::pick(&o.styles)?);
    let vars = variants(o, &plan)?;
    let dir = root.join("cache/playtest").join(game);
    let old = std::fs::read_to_string(dir.join("report.json")).ok().and_then(|t| serde_json::from_str(&t).ok());
    tidy(&dir)?;
    let (mut all, mut reached) = (All::default(), BTreeSet::new());
    let numbers: Vec<usize> = (0..o.runs).collect();
    for wave in numbers.chunks(WAVE) {
        let one = |k: &usize, seat: &mut Seat| {
            let (var, who) = (k % vars.len(), k / vars.len());
            let order = Order {
                number: k + 1,
                seed: o.seed + who as u64,
                style: styles[who % styles.len()],
                scene: &scene,
                time: o.time,
                before: vars[var].1.clone(),
                variant: vars[var].0.clone(),
                past: &all.cover,
            };
            run::run(&a, &plan, &order, seat)
        };
        let done: Vec<Run> = crew::all(wave, o.threads, one);
        for r in done {
            eprintln!(
                "{:>3}  {:<10} {:<5} {:?} after {:.0} s, {} deaths, {} findings, {:.0} s to compute  {}",
                r.number,
                r.style,
                r.device,
                r.outcome,
                r.t,
                r.deaths.len(),
                r.found.len(),
                r.secs,
                r.variant
            );
            reached.extend(r.goals.keys().cloned());
            all.add(r, &dir)?;
        }
    }
    all.settle(&|n| reached.contains(n), &plan.known, &dir);
    let lost = plan.known.iter().filter(|k| k.must && !all.items.iter().any(|i| k.is(&i.finding)));
    let lost: Vec<_> = lost.map(|k| json!({ "kind": k.kind, "scene": k.scene, "at": k.at, "why": k.why })).collect();
    let gone = report::compare(&mut all.items, old);
    if o.pictures > 0 && !all.items.is_empty() {
        picture::take(root, game, &plan, &dir, &mut all.items, o.pictures)?;
    }
    let head = report::Head { game, seed: o.seed, secs: begun.elapsed().as_secs_f32() };
    let mut r = report::build(&a, &all, gone, &head, &dir)?;
    r["not_found"] = lost.into();
    std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&r)?)?;
    std::fs::write(dir.join("report.html"), page::html(&r))?;
    Ok(short(&r, &dir))
}
fn tidy(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for f in std::fs::read_dir(dir)?.flatten() {
        if f.path().extension().is_some_and(|x| x == "replay" || x == "png") {
            std::fs::remove_file(f.path())?;
        }
    }
    Ok(())
}
fn short(r: &Value, dir: &Path) -> Value {
    let list = r["findings"].as_array().map_or(&[][..], |f| f);
    let line = |f: &Value| {
        json!({ "id": f["id"], "kind": f["kind"], "weight": f["weight"], "scene": f["scene"], "at": f["at"],
                "text": f["text"], "runs": f["runs"], "new": f["new"], "known": f["known"],
                "reproduced": f["reproduced"],
                "replay": dir.join(f["replay"].as_str().unwrap_or("")) })
    };
    json!({
        "report": dir.join("report.html"),
        "runs": r["runs"].as_array().map_or(0, |v| v.len()),
        "seconds": r["seconds"],
        "findings": list.iter().map(line).collect::<Vec<_>>(),
        "gone": r["gone"].as_array().map_or(0, |v| v.len()),
        "not_found": r["not_found"],
        "balance": r["balance"],
        "missing": r["coverage"]["missing"],
    })
}
pub fn bad(r: &Value) -> usize {
    let worst = |f: &&Value| f["weight"] == 3 && f["known"].is_null();
    let n = |k: &str| r[k].as_array().map_or(&[][..], |v| v);
    n("findings").iter().filter(worst).count() + n("not_found").len()
}

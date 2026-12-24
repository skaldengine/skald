//! `skald sim balance`: viele Läufe nebeneinander, einer je Kombination von Werten.
use super::{Time, World, run::words, table};
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::Deserialize;
use serde_json::json;
use skald_core::files::Workspace;
use skald_sim::{
    SimDesc,
    trial::{Outcome, Try, balance, combine},
};

/// Mehr Läufe auf einmal will niemand lesen
const MOST: usize = 2000;

#[derive(Args, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Opts {
    #[command(flatten)]
    #[serde(flatten)]
    world: World,
    #[command(flatten)]
    #[serde(flatten)]
    time: Time,
    /// Values to try: param.rain=0.1,0.2,0.4. May be repeated, then every combination runs
    #[arg(long = "try", value_name = "KEY=A,B,C")]
    r#try: Vec<String>,
    /// Runs per combination with other random numbers
    #[arg(long, default_value_t = 1)]
    seeds: u64,
    /// What should hold, for example "people > 500". The answer says for how much of the time it did
    #[arg(long)]
    goal: Option<String>,
    /// Numbers to print at the end of each run
    #[arg(long, value_delimiter = ',')]
    show: Vec<String>,
    /// The result as JSON
    #[arg(long)]
    json: bool,
}
pub fn run(root: &Workspace, game: &str, o: &Opts) -> Result<String> {
    let r = o.world.open(root, game)?;
    let tries = o.r#try.iter().map(|t| tried(t)).collect::<Result<Vec<_>>>()?;
    ensure!(!tries.is_empty(), "say what to try: --try param.rain=0.1,0.2,0.4");
    let seeds: Vec<u64> = (0..o.seeds.max(1)).map(|k| r.seed + k).collect();
    let many = combine(&tries).len() * seeds.len();
    ensure!(many <= MOST, "that would be {many} runs, at most {MOST} are possible");
    let desc = SimDesc::read(&r.files, &r.sets)?;
    let t = desc.time();
    let days = o.time.steps(&desc, 10.0) as f32 * t.tick / t.day;
    let show = if o.show.is_empty() { usual(&desc) } else { o.show.clone() };
    let mut all = balance(&r.files, &r.sets, &tries, &seeds, days, o.goal.as_deref(), &show, &*r.land)?;
    // Das Beste zuerst: hält am längsten, dann erfüllt am öftesten das Ziel
    let rank = |a: &Outcome| (a.error.is_none(), a.tip.as_ref().map_or(f32::MAX, |t| t.day), a.good);
    all.sort_by(|a, b| rank(b).partial_cmp(&rank(a)).unwrap_or(std::cmp::Ordering::Equal));
    Ok(if o.json { as_json(&all, &show) } else { as_table(&all, &show, o, days) })
}
fn tried(t: &str) -> Result<Try> {
    let (k, v) = super::pair(t).with_context(|| "--try")?;
    // Kommas in Klammern gehören zum Wert
    let (mut deep, mut values) = (0, vec![String::new()]);
    for c in v.chars() {
        match c {
            '[' | '(' | '{' => deep += 1,
            ']' | ')' | '}' => deep -= 1,
            _ => {}
        }
        if c == ',' && deep == 0 { values.push(String::new()) } else { values.last_mut().unwrap().push(c) }
    }
    Ok(Try { key: k, values: values.into_iter().map(|v| v.trim().to_string()).collect() })
}
fn usual(d: &SimDesc) -> Vec<String> {
    let first = if d.has_town() {
        vec!["people", "mood", "idle", "purse"]
    } else if d.has_factory() {
        vec!["busy", "power"]
    } else {
        vec![]
    };
    // Eine Fabrik misst sich an dem, was sie verkauft. Verkauft sie nichts, an allem, was sie macht
    let sold = |g: &&String| d.part.values().any(|p| p.sells.contains_key(*g));
    let made = |g: &&String| d.recipe.values().any(|r| r.makes.contains_key(*g));
    let any = d.goods.keys().any(|g| sold(&g));
    let goods = d.goods.keys().filter(|g| d.has_factory() && if any { sold(g) } else { made(g) });
    let money = d.start.money.filter(|_| d.has_factory()).map(|_| "money".to_string());
    let first = first.into_iter().map(String::from).chain(money);
    first.chain(d.kind.keys().cloned()).chain(goods.map(|g| format!("rate.{g}"))).take(8).collect()
}
fn as_table(all: &[Outcome], show: &[String], o: &Opts, days: f32) -> String {
    let mut head: Vec<String> = all.first().map_or(vec![], |a| a.set.iter().map(|s| s.0.clone()).collect());
    head.extend((o.seeds > 1).then(|| "seed".to_string()));
    head.extend(show.iter().cloned());
    head.extend(o.goal.is_some().then(|| "goal".to_string()));
    head.push("tips over".into());
    let mut rows = vec![head];
    let mut notes = vec![];
    for a in all {
        let mut r: Vec<String> = a.set.iter().map(|s| s.1.clone()).collect();
        r.extend((o.seeds > 1).then(|| a.seed.to_string()));
        r.extend(show.iter().enumerate().map(|(k, _)| table::number(a.last.get(k).copied().unwrap_or(f32::NAN))));
        r.extend(o.goal.is_some().then(|| format!("{:.0} %", a.good * 100.0)));
        r.push(match (&a.error, &a.tip) {
            (Some(_), _) => "error".into(),
            (_, Some(t)) => format!("day {:.1}", t.day),
            _ => "never".into(),
        });
        let set = || a.set.iter().map(|s| format!("{}={}", s.0, s.1)).collect::<Vec<_>>().join(" ");
        if let Some(t) = a.error.clone().or_else(|| a.tip.as_ref().map(words)) {
            notes.push(format!("{}: {t}", set()));
        }
        rows.push(r);
    }
    let more = notes.len().saturating_sub(8);
    notes.truncate(8);
    if more > 0 {
        notes.push(format!("… and {more} more"));
    }
    let stable = all.iter().filter(|a| a.tip.is_none() && a.error.is_none()).count();
    let what = format!("{stable} of {} runs are still standing after {days:.0} days.", all.len());
    format!("{}\n{what}\n{}{}", table::grid(&rows), notes.join("\n"), if notes.is_empty() { "" } else { "\n" })
}
fn as_json(all: &[Outcome], show: &[String]) -> String {
    let one = |a: &Outcome| {
        let last: serde_json::Map<_, _> = show.iter().cloned().zip(a.last.iter().map(|v| json!(v))).collect();
        let set: serde_json::Map<_, _> = a.set.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
        json!({
            "set": set, "seed": a.seed, "last": last, "goal": a.good, "error": a.error,
            "tips_over_on_day": a.tip.as_ref().map(|t| t.day), "why": a.tip.as_ref().map(words),
        })
    };
    format!("{}\n", json!(all.iter().map(one).collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_with_commas_inside() {
        let t = tried("people.start=100, 200").unwrap();
        assert_eq!((&t.key[..], t.values), ("people.start", vec!["100".into(), "200".into()]));
        assert_eq!(tried("layer.a.start=noise(x, z, 3),1").unwrap().values.len(), 2);
        assert!(tried("rain").is_err());
    }
}

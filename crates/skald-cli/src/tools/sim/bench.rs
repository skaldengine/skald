//! `skald sim bench` und `skald sim rules`: Was kostet ein Schritt, und welche Regel?
use super::{Time, World, table};
use anyhow::Result;
use clap::Args;
use serde::Deserialize;
use skald_core::files::Workspace;
use skald_sim::Sim;
use std::{fmt::Write, time::Instant};

#[derive(Args, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Opts {
    #[command(flatten)]
    #[serde(flatten)]
    world: World,
    #[command(flatten)]
    #[serde(flatten)]
    time: Time,
    /// Start with this many people
    #[arg(long)]
    people: Option<u32>,
}
impl Opts {
    fn sim(&self, root: &Workspace, game: &str) -> Result<Sim> {
        let mut r = self.world.open(root, game)?;
        r.sets.extend(self.people.map(|n| ("people.start".into(), n.to_string())));
        r.sim()
    }
}
/// Ein Tag, damit jede Stunde einmal vorkommt
pub fn bench(root: &Workspace, game: &str, o: &Opts) -> Result<String> {
    let t = Instant::now();
    let mut s = o.sim(root, game)?;
    let start = t.elapsed().as_secs_f32();
    let n = o.time.steps(&s.desc, 1.0);
    let mut all = Vec::with_capacity(n as usize);
    let mut sums = [0_u64; 10];
    for _ in 0..n {
        let t = Instant::now();
        s.step();
        all.push(t.elapsed().as_secs_f32() * 1000.0);
        s.events.clear();
        let p = s.spent;
        let f = s.factory.as_ref().map_or([0; 4], |f| f.spent);
        let own = [p.rules, p.layers, p.goals, p.walk, p.town, p.factory];
        sums.iter_mut().zip(own.into_iter().chain(f)).for_each(|(a, b)| *a += b);
    }
    all.sort_by(f32::total_cmp);
    let at = |q: f32| all[((all.len() - 1) as f32 * q) as usize];
    let mean = all.iter().sum::<f32>() / n as f32;
    let live: Vec<_> = s.stage.tables.iter().skip(1).map(|t| format!("{} {}", t.count(), t.name)).collect();
    let mut out = format!("{}\nBuilt in {start:.1} s, {n} steps of {} s\n\n", live.join(", "), s.stage.tick);
    let mut rows = vec![["ms per step", ""].map(String::from).to_vec()];
    for (k, v) in [("mean", mean), ("half are below", at(0.5)), ("99 % are below", at(0.99)), ("longest", at(1.0))] {
        rows.push(vec![k.into(), format!("{v:.3}")]);
    }
    let names = ["rules", "layers", "goals", "ways", "town", "factory"];
    let parts = ["  belts and power", "  arms", "  machines and pipes", "  wagons"];
    let many = if s.factory.is_some() { 10 } else { 5 };
    for (k, v) in names.iter().chain(&parts).zip(sums).take(many) {
        rows.push(vec![k.to_string(), format!("{:.3}", v as f64 / 1e6 / n as f64)]);
    }
    out += &table::grid(&rows);
    let t = Instant::now();
    let saved = s.save()?;
    let _ = writeln!(
        out,
        "\nSaved state: {:.2} MB in {:.0} ms",
        saved.len() as f32 / 1e6,
        t.elapsed().as_secs_f32() * 1000.0
    );
    Ok(out)
}
pub fn all_rules(root: &Workspace, game: &str, o: &Opts) -> Result<String> {
    let mut s = o.sim(root, game)?;
    let n = o.time.steps(&s.desc, 0.25);
    let mut sums = vec![(0, 0); s.rules.len()];
    for _ in 0..n {
        s.step();
        s.events.clear();
        sums.iter_mut().zip(&s.rules).for_each(|(a, r)| *a = (a.0 + r.touched, a.1 + r.spent));
    }
    Ok(rules(&s, &sums, n))
}
/// `sums`: Zeilen und Nanosekunden je Regel über `n` Schritte
fn rules(s: &Sim, sums: &[(u64, u64)], n: u32) -> String {
    let mut rows = vec![["rule", "for", "touched per step", "µs per step"].map(String::from).to_vec()];
    let n = n.max(1) as f64;
    for (r, (touched, spent)) in s.rules.iter().zip(sums) {
        rows.push(vec![
            r.name.clone(),
            s.stage.tables[r.table].name.clone(),
            format!("{:.1}", *touched as f64 / n),
            format!("{:.1}", *spent as f64 / 1e3 / n),
        ]);
    }
    if rows.len() == 1 { "This simulation has no rules\n".into() } else { table::grid(&rows) }
}

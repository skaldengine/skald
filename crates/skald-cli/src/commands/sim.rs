//! `sim`: die Simulation der laufenden Szene fragen, ihr Tempo ändern, ihren Plan aufschreiben.
use super::{
    Command,
    args::{Args, Kind::*, may, must},
};
use crate::{dev::Dev, session::Session};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::sim::{Living, code, decode, person};
use skald_sim::{Ask, trial};

pub const SIM: Command = Command::new(
    "sim",
    "Ask the simulation of the running scene. do = state (time, counts, last numbers), ask (of = \"mean(people, \
     mood)\", or a kind with when = \"food < 0.2\" for a list), why (without of: what is stuck and what would help; of \
     = id of a person, building, cart or part of a factory: why it does what it does), plan (of = file, writes what \
     is built as [[start.…]]), speed (of = 0, 1, 10, …).",
    &[
        must("do", Text, "state, ask, why, plan or speed"),
        may("of", Text, "Question, kind, id, file or speed"),
        may("when", Text, "For ask with a kind: condition"),
        may("count", Num, "For ask with a kind: at most this many, default 10"),
    ],
    sim,
);

fn sim(_: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let of = a.text("of");
    let mut w = s.e.game.world.borrow_mut();
    let name = w.scene_name.clone();
    let l =
        w.sim.as_mut().with_context(|| format!("the scene '{name}' has no simulation, see skald docs simulation"))?;
    let need = |what: &str| of.with_context(|| format!("sim: say {what}"));
    match a.need_text("do")? {
        "state" => Ok(state(l)),
        "ask" => ask(l, need("what to ask, for example \"mean(people, mood)\"")?, a),
        "why" => of.map_or_else(|| Ok(json!({"stuck": trial::stuck(&l.sim)})), |id| why(l, id)),
        "speed" => {
            let v: f32 = need("how fast")?.parse().context("sim speed: expected a number")?;
            (l.sim.clock.paused, l.sim.clock.speed) = (v <= 0.0, if v > 0.0 { v } else { l.sim.clock.speed });
            Ok(state(l))
        }
        "plan" => {
            let file = need("which file to write")?;
            let text = crate::tools::sim::run::plan(&l.sim)?;
            std::fs::write(file, &text).with_context(|| format!("cannot write {file}"))?;
            Ok(json!({"file": file, "lines": text.lines().count()}))
        }
        o => bail!("sim: '{o}' is not one of state, ask, why, plan, speed"),
    }
}
fn state(l: &Living) -> Value {
    let (s, c) = (&l.sim, &l.sim.clock);
    let n: serde_json::Map<_, _> = s.stage.tables.iter().skip(1).map(|t| (t.name.clone(), json!(t.count()))).collect();
    let last: serde_json::Map<_, _> =
        s.series.names().filter_map(|n| Some((n.clone(), json!(s.series.last(n)?)))).collect();
    let p = s.spent;
    let ms = |v: u64| json!((v as f64 / 1e3).round() / 1e3);
    json!({
        "simulation": l.name, "day": c.day(), "hour": c.hour(), "speed": c.speed, "paused": c.paused,
        "behind": c.behind, "count": n, "numbers": last,
        "last_step_ms": {"rules": ms(p.rules), "layers": ms(p.layers), "goals": ms(p.goals), "ways": ms(p.walk),
            "town": ms(p.town), "factory": ms(p.factory)},
    })
}
fn ask(l: &mut Living, of: &str, a: &Args) -> Result<Value> {
    if of.contains('(') {
        let q = Ask::read(&l.sim.stage, of)?;
        return Ok(json!({"ask": of, "answer": l.sim.stage.ask(&q)}));
    }
    let most = a.num("count").map_or(10, |n| n.max(1.0) as usize);
    let q = Ask::new(&l.sim.stage, "count", of, None, a.text("when"))?;
    let all = l.sim.stage.ask(&q);
    let rows = l.sim.stage.find(&q, most);
    let some: Vec<_> = rows.into_iter().map(|r| person(&l.sim, q.table, r)).collect();
    Ok(json!({"count": all, "first": some}))
}
fn why(l: &Living, id: &str) -> Result<Value> {
    let n: u64 =
        id.parse().with_context(|| format!("sim why: '{id}' is not an id. skald sim ask people lists some"))?;
    let (t, i) = decode(n);
    let s = &l.sim.stage;
    let row = s.tables.get(t).and_then(|t| t.at(i));
    ensure!(row.is_some(), "sim why: nothing has the id {id} any more");
    let row = row.unwrap();
    let factory = || l.sim.factory.as_ref().map(|f| f.explain(s, t, row));
    let text = l.sim.town.as_ref().map(|w| w.explain(s, t, row)).or_else(factory).filter(|t| !t.is_empty());
    Ok(json!({"id": code(t, i), "why": text, "is": person(&l.sim, t, row)}))
}

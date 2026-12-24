//! `anim`: Warum bewegt sich diese Figur so? Zustände, Aufnahmen, Ebenen und wie sehr ihre Füße rutschen.
use super::{
    Command,
    args::{Args, Kind::*, may},
};
use crate::{
    dev::Dev,
    engine::{idle, measure::r2},
    session::Session,
};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use skald_core::world::Entity;

pub const ANIM: Command = Command::new(
    "anim",
    "How characters move and why. list: state, recording and clip of everybody. explain <name>: why the pose is as it \
     is. graph <name>: states, ways out and layers with the current numbers. slide <name>: run the game on and measure \
     how far standing feet slide.",
    &[
        may("what", Text, "list, explain, graph or slide. Default: list"),
        may("name", Text, "Name of the entity"),
        may("seconds", Num, "slide: how long to measure, default 3"),
    ],
    anim,
);

fn anim(d: &mut Dev, s: &mut Session, a: &Args) -> Result<Value> {
    let name = a.text("name").unwrap_or("");
    match a.text("what").unwrap_or("list") {
        "list" => Ok(list(s)),
        "explain" => of(s, name, |e| {
            let c = e.char.as_ref().unwrap();
            let mut j = c.anim.explain();
            if let Some(a) = &c.last_act {
                let next = a.next.as_ref().map(|n| json!({ "clip": n.0, "cost": r2(n.1) }));
                j["act"] = json!({ "asked": a.what, "clip": a.clip, "cost": r2(a.cost), "instead": next });
            }
            Ok(j)
        }),
        "graph" => of(s, name, |e| {
            let g = e.char.as_ref().unwrap().anim.graph();
            g.with_context(|| format!("anim graph: '{name}' has no `moves = \"…\"` in its file in characters/"))
        }),
        "slide" => slide(d, s, name, a.num("seconds").unwrap_or(3.0)),
        x => bail!("anim: '{x}' is unknown. Allowed: list, explain, graph, slide"),
    }
}
fn of<T>(s: &Session, name: &str, f: impl FnOnce(&Entity) -> Result<T>) -> Result<T> {
    let w = s.e.game.world.borrow();
    match w.entities.iter().find(|e| e.name == name && e.char.is_some()) {
        Some(e) => f(e),
        None => bail!("anim: there is no character '{name}'. `skald anim` lists all of them"),
    }
}
fn list(s: &Session) -> Value {
    let w = s.e.game.world.borrow();
    let all = w.entities.iter().filter_map(|e| {
        let mut j = e.char.as_ref()?.anim.summary();
        (j["name"], j["kind"]) = (json!(e.name), json!(e.char.as_ref()?.name));
        Some(j)
    });
    let (all, f) = (all.collect::<Vec<_>>(), w.figures);
    let per = |x: f64| r2((x * 1000.0 / f64::from(f.frames.max(1))) as f32);
    json!({ "characters": all, "ms_per_frame": { "walking": per(f.walk), "posing": per(f.pose) } })
}
fn slide(d: &mut Dev, s: &mut Session, name: &str, secs: f32) -> Result<Value> {
    s.paused = true;
    let (mut sum, mut worst, mut when) = (0.0, 0.0f32, String::new());
    let n = (secs * 60.0).clamp(1.0, 3600.0) as u32;
    for k in 0..n {
        s.advance(idle(), 1, &d.eye)?;
        let (v, what) = of(s, name, |e| {
            let a = &e.char.as_ref().unwrap().anim;
            Ok((a.motion.as_ref().map_or(0.0, |m| m.slide), a.summary()["motion"].as_str().unwrap_or("").to_string()))
        })?;
        sum += v / 60.0;
        if v > worst {
            (worst, when) = (v, format!("{:.2} s, {what}", f64::from(k) / 60.0));
        }
    }
    Ok(json!({ "seconds": secs, "slid_cm": r2(sum * 100.0), "cm_per_second": r2(sum * 100.0 / secs),
        "worst_cm_per_second": r2(worst * 100.0), "worst_at": when }))
}

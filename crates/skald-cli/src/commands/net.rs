//! `net`: die Verbindung des laufenden Spiels, auch als `skald net stats`.
use super::{Command, args::Args};
use crate::{dev::Dev, session::Session};
use anyhow::{Context, Result};
use serde_json::{Map, Value, json};

pub const NET: Command = Command::new(
    "net",
    "The connection of the running game: players, ping, loss, bytes, corrections (also 'skald net stats').",
    &[],
    net,
);

fn net(_: &mut Dev, s: &mut Session, _: &Args) -> Result<Value> {
    let n = s.e.game.net.as_ref().context("this game has no net.toml: skald docs networking")?;
    let mut n = n.borrow_mut();
    let round = |v: f64| json!((v * 1000.0).round() / 1000.0);
    let all: Map<String, Value> = n.stats().into_iter().map(|(k, v)| (k.into(), round(v))).collect();
    let one = |(k, p): (usize, &skald_core::net::Player)| {
        json!({
            "id": k + 1, "name": p.name, "here": p.here, "bot": p.bot, "watcher": n.is_watcher(k),
            "ping": p.ping.round(), "figure": p.figure,
        })
    };
    let players: Vec<Value> = n.crowd().map(one).collect();
    Ok(json!({
        "server": n.leads(), "online": n.online(), "me": n.me.map(|k| k + 1), "players": players, "numbers": all,
    }))
}

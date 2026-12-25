//! `skald net find`: offene Spiele im eigenen Netz und im Verzeichnis.
use anyhow::{Context, Result};
use serde_json::json;
use skald_core::assets::Folder;
use skald_core::files::Workspace;
use skald_core::net::Rules;
use skald_net::{door::number, lan::Finder, secret::spell};
use skald_server::place;
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

pub fn find(root: &Workspace, game: &str, seconds: f32) -> Result<()> {
    let text = std::fs::read_to_string(root.game(game).join("net.toml"))
        .with_context(|| format!("'{game}' has no net.toml, so it cannot be played together"))?;
    let packs = Folder::open(root, game)?.packs;
    let rules = Rules::with_packages(&text, &packs).context("net.toml")?;
    let local = std::env::var("SKALD_NET").is_ok_and(|v| v == "local");
    let mut f = Finder::new(number(game), local)?;
    f.directory = Some(rules.desc.directory.trim()).filter(|d| !d.is_empty()).and_then(place);
    let t = Instant::now();
    while t.elapsed().as_secs_f32() < seconds.clamp(0.2, 60.0) {
        f.pump(t.elapsed().as_micros() as u64 + 1);
        std::thread::sleep(Duration::from_millis(5));
    }
    let one = |(at, g): (&SocketAddr, &skald_net::lan::Found)| {
        json!({
            "name": g.info.name, "tags": g.info.tags, "scene": g.info.scene, "players": g.info.players, "most": g.info.most,
            "locked": g.info.locked, "ping_ms": g.ping.map(|p| p.round()), "from_directory": g.far,
            "address": format!("{at}#{}", spell(&g.info.key)),
        })
    };
    println!("{}", crate::client::pretty(&json!({ "games": f.games.iter().map(one).collect::<Vec<_>>() })));
    Ok(())
}

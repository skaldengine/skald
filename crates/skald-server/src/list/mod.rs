//! `skald directory`: die Liste offener Spiele, für alle, die einen eigenen kleinen Rechner im Netz haben. Spiele fragen
//! sie über UDP, mit `--web` sehen sie auch Menschen in ihrem Browser.
mod web;

use crate::signal;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use skald_net::{
    directory::{Directory, PORT},
    door::{Info, number},
    line::Udp,
    secret::spell,
};
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};
use web::Web;

#[derive(Clone, Debug, PartialEq)]
pub struct Opts {
    pub port: u16,
    /// Anschluss oder Adresse der Seite, `None`: keine Seite
    pub web: Option<String>,
    /// Nur diese Spiele: `name` oder `name=Titel`. Leer: alle, die sich melden
    pub games: Vec<String>,
    /// Überschrift der Seite
    pub title: String,
    pub local: bool,
    pub seconds: Option<f32>,
}
impl Default for Opts {
    fn default() -> Self {
        Self { port: PORT, web: None, games: vec![], title: "Open games".into(), local: false, seconds: None }
    }
}
/// Ein Spiel, das die Liste mit Namen kennt. Server nennen nur seine Nummer
struct Known {
    number: u64,
    name: String,
    title: String,
}
impl Known {
    fn read(t: &str) -> Self {
        let (name, title) = t.split_once('=').map_or((t, t), |(n, t)| (n, t));
        let (name, title) = (name.trim(), title.trim());
        Self { number: number(name), name: name.into(), title: title.into() }
    }
}
pub fn run(o: &Opts) -> Result<()> {
    signal::watch();
    let mut u = Udp::open(o.port, o.local)
        .with_context(|| format!("UDP port {} cannot be opened, another program uses it", o.port))?;
    let known: Vec<Known> = o.games.iter().map(|g| Known::read(g)).collect();
    let web = o.web.as_deref().map(|at| Web::open(at, o.local, &o.title)).transpose()?;
    println!("{}", json!({ "event": "open", "port": o.port, "web": web.as_ref().map(|w| w.at.to_string()) }));
    let mut d = Directory::default();
    d.only = known.iter().map(|k| k.number).collect();
    let (t, mut old, mut shown) = (Instant::now(), 0, None::<Instant>);
    while !signal::asked() && o.seconds.is_none_or(|s| t.elapsed().as_secs_f32() < s) {
        d.pump(&mut u, t.elapsed().as_micros() as u64 + 1);
        if d.len() != old {
            old = d.len();
            println!("{}", json!({ "games": old }));
        }
        if let Some(w) = &web
            && shown.is_none_or(|s| s.elapsed() > Duration::from_secs(2))
        {
            shown = Some(Instant::now());
            w.show(json!({ "games": d.games().map(|g| row(&known, g)).collect::<Vec<_>>() }).to_string());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    signal::done();
    Ok(())
}
/// Eine Zeile der Liste. Alles darin sagt der Server auch jedem, der ihn selbst fragt
fn row(known: &[Known], (at, game, i): (SocketAddr, u64, &Info)) -> Value {
    let k = known.iter().find(|k| k.number == game);
    json!({
        "game": k.map(|k| &k.name), "title": k.map(|k| &k.title), "name": i.name, "tags": i.tags, "scene": i.scene,
        "players": i.players, "most": i.most, "password": i.locked, "address": format!("{at}#{}", spell(&i.key)),
    })
}

#[test]
fn a_row_says_how_to_join() {
    let known = [Known::read("tal=The Valley"), Known::read("hof")];
    assert_eq!((&known[0].title[..], &known[1].title[..]), ("The Valley", "hof"));
    let i = Info { name: "Mine <b>".into(), players: 3, most: 60, ..Default::default() };
    let at: SocketAddr = "10.0.0.2:7461".parse().unwrap();
    let r = row(&known, (at, number("tal"), &i));
    assert_eq!((r["game"].as_str(), r["title"].as_str()), (Some("tal"), Some("The Valley")));
    assert!(r["address"].as_str().unwrap().starts_with("10.0.0.2:7461#"));
    assert!(row(&known, (at, 7, &i))["game"].is_null());
}

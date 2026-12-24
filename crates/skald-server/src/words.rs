//! Die Kommandozeile eines fertigen Servers. Drei Dinge in einem Programm, denn auf einem kleinen gemieteten Rechner
//! laufen oft alle drei: der Server eines Spiels, der Vermittler für Räume und die Liste offener Spiele.
use crate::{ListOpts, Opts, RelayOpts, settings};
use std::str::FromStr;

/// Name, was dahinter steht, Erklärung
type Row = (&'static str, &'static str, &'static str);

const HOST: [Row; 17] = [
    ("--world", "FOLDER", "Keep the world and everybody in it in this folder"),
    ("--keep", "FILE", "Keep only what the scripts remember, in this file"),
    ("--scene", "NAME", "Scene to begin with"),
    ("--name", "TEXT", "Name in the lists of open games"),
    ("--tags", "TEXT", "Text for those who look for a game, up to 128 bytes"),
    ("--players", "NUMBER", "Most players, default is what the game allows"),
    ("--password", "TEXT", "Only who knows it may join"),
    ("--tokens", "FILE", "Key from 'skald net token --new-key': only who has a ticket may join"),
    ("--port", "NUMBER", "UDP port, default is the one of the game"),
    ("--directory", "ADDRESS", "Appear in this list of open games"),
    ("--room", "", "Others join with a code, through a relay"),
    ("--relay", "ADDRESS", "Relay for that room"),
    ("--relay-only", "", "Tell nobody in the room the address of this computer"),
    ("--local", "", "Only for programs on this computer"),
    ("--settings", "FILE", "Read all of this from a file. What is said here counts more"),
    ("--seconds", "NUMBER", "Stop after this time"),
    ("--version", "", "Show the version of the engine"),
];
const RELAY: [Row; 6] = [
    ("--port", "NUMBER", "UDP port, default 7459"),
    ("--rooms", "NUMBER", "Most rooms at a time, default 1000"),
    ("--room-rate", "KB", "Most kB per second through one room, default 1500"),
    ("--rate", "KB", "Most kB per second in total, default 12000"),
    ("--local", "", "Only for programs on this computer"),
    ("--seconds", "NUMBER", "Stop after this time"),
];
const LIST: [Row; 6] = [
    ("--port", "NUMBER", "UDP port for the games, default 7460"),
    ("--web", "PORT", "Show the list to browsers on this TCP port, or at an address such as 127.0.0.1:8080"),
    ("--title", "TEXT", "Headline of that page"),
    ("--only", "NAME=TITLE", "List only this game. NAME is its folder, TITLE what the page shows. May come often"),
    ("--local", "", "Only for programs on this computer"),
    ("--seconds", "NUMBER", "Stop after this time"),
];

#[derive(Debug, PartialEq)]
pub enum Asked {
    Host(Box<Opts>),
    Relay(RelayOpts),
    List(ListOpts),
    Version,
    /// Der fertige Text
    Help(String),
}
/// Alle Angaben in der Reihenfolge, in der sie kamen
struct Given(Vec<(&'static str, String)>);
impl Given {
    /// `None`: Jemand will die Hilfe sehen
    fn read(rows: &[Row], words: impl Iterator<Item = String>) -> Result<Option<Self>, String> {
        let (mut all, mut words) = (vec![], words);
        while let Some(w) = words.next() {
            if matches!(&w[..], "--help" | "-h") {
                return Ok(None);
            }
            // Auch `--port=7461` ist üblich
            let (name, mut with) = w.split_once('=').map_or((&w[..], None), |(n, v)| (n, Some(v.to_string())));
            let Some(r) = rows.iter().find(|r| r.0 == name) else {
                let known: Vec<_> = rows.iter().map(|r| r.0).collect();
                return Err(format!("Unknown argument '{w}', only {} are allowed.", known.join(", ")));
            };
            if r.1.is_empty() {
                if with.is_some() {
                    return Err(format!("'{name}' stands alone, without '='."));
                }
            } else if with.is_none() {
                with = Some(words.next().ok_or_else(|| format!("Something is missing after '{name}'."))?);
            }
            all.push((r.0, with.unwrap_or_default()));
        }
        Ok(Some(Self(all)))
    }
    fn has(&self, name: &str) -> bool {
        self.0.iter().any(|g| g.0 == name)
    }
    fn all(&self, name: &str) -> impl Iterator<Item = &String> {
        self.0.iter().filter(move |g| g.0 == name).map(|g| &g.1)
    }
    /// Steht etwas mehrmals da, gilt das Letzte
    fn text(&self, name: &str) -> Option<String> {
        self.all(name).last().cloned()
    }
    fn number<T: FromStr + PartialOrd + Default>(&self, name: &str) -> Result<Option<T>, String> {
        let Some(t) = self.text(name) else { return Ok(None) };
        let n = t.parse::<T>().ok().filter(|n| *n > T::default());
        n.map(Some).ok_or_else(|| format!("'{t}' does not fit {name}, it has to be a number above 0."))
    }
}
/// Der Fehler ist ein fertiger Satz. `name`: das Programm, so wie man es aufruft
pub fn parse(name: &str, words: impl Iterator<Item = String>) -> Result<Asked, String> {
    let mut words = words.peekable();
    if words.next_if(|w| w == "relay").is_some() {
        let Some(g) = Given::read(&RELAY, words)? else {
            return Ok(Asked::Help(help(&format!("{name} relay"), "Bring players in rooms together.", &RELAY)));
        };
        return relay(&g).map(Asked::Relay);
    }
    if words.next_if(|w| w == "directory").is_some() {
        let Some(g) = Given::read(&LIST, words)? else {
            return Ok(Asked::Help(help(&format!("{name} directory"), "Keep a list of open games.", &LIST)));
        };
        return list(&g).map(Asked::List);
    }
    let Some(g) = Given::read(&HOST, words)? else {
        let what = format!(
            "Run the game beside this program as a server.\n'{name} relay' brings players in rooms together, \
             '{name} directory' keeps a list of open games."
        );
        return Ok(Asked::Help(help(name, &what, &HOST)));
    };
    if g.has("--version") {
        return Ok(Asked::Version);
    }
    host(&g).map(|o| Asked::Host(Box::new(o)))
}
fn host(g: &Given) -> Result<Opts, String> {
    let mut o = match g.text("--settings") {
        Some(p) => settings::read(p.as_ref()).map_err(|e| format!("{e:#}"))?,
        None => Opts::default(),
    };
    // Ein Ordner hier ersetzt die Datei von dort und umgekehrt
    if g.has("--world") || g.has("--keep") {
        (o.world, o.keep) = (g.text("--world").map(Into::into), g.text("--keep").map(Into::into));
    }
    for (name, to) in [("--name", &mut o.name), ("--tags", &mut o.tags), ("--password", &mut o.password)] {
        g.text(name).into_iter().for_each(|t| *to = t);
    }
    for (name, to) in [("--scene", &mut o.scene), ("--directory", &mut o.directory), ("--relay", &mut o.relay)] {
        *to = g.text(name).or(to.take());
    }
    for (name, to) in [("--room", &mut o.room), ("--relay-only", &mut o.relay_only), ("--local", &mut o.local)] {
        *to |= g.has(name);
    }
    o.tokens = g.text("--tokens").map(Into::into).or(o.tokens);
    o.players = g.number("--players")?.or(o.players);
    o.port = g.number("--port")?.or(o.port);
    o.seconds = g.number("--seconds")?.or(o.seconds);
    if o.world.is_some() && o.keep.is_some() {
        return Err("'--world' and '--keep' do not go together, a world keeps everything that --keep does.".into());
    }
    if !o.room && (o.relay.is_some() || o.relay_only) {
        return Err("'--relay' and '--relay-only' only work together with '--room'.".into());
    }
    Ok(o)
}
fn relay(g: &Given) -> Result<RelayOpts, String> {
    let d = RelayOpts::default();
    Ok(RelayOpts {
        port: g.number("--port")?.unwrap_or(d.port),
        rooms: g.number("--rooms")?.unwrap_or(d.rooms),
        room_rate: g.number("--room-rate")?.unwrap_or(d.room_rate),
        rate: g.number("--rate")?.unwrap_or(d.rate),
        local: g.has("--local"),
        seconds: g.number("--seconds")?,
    })
}
fn list(g: &Given) -> Result<ListOpts, String> {
    let d = ListOpts::default();
    Ok(ListOpts {
        port: g.number("--port")?.unwrap_or(d.port),
        web: g.text("--web"),
        games: g.all("--only").cloned().collect(),
        title: g.text("--title").unwrap_or(d.title),
        local: g.has("--local"),
        seconds: g.number("--seconds")?,
    })
}
fn help(name: &str, what: &str, rows: &[Row]) -> String {
    let row = |(a, v, t): &Row| format!("  {:<23}{t}\n", format!("{a} {v}"));
    format!("{what}\n\nUsage: {name} [options]\n\n{}", rows.iter().map(row).collect::<String>())
}

#[cfg(test)]
mod tests;

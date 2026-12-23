//! Womit ein ausgeliefertes Spiel gestartet werden darf: seine wenigen Angaben und ihre Hilfe.
use crate::link::Link;
use std::path::PathBuf;

const ARGS: [(&str, &str); 14] = [
    ("--window", "Play in a window instead of full screen"),
    ("--mute", "No sound"),
    ("--hitches", "Record frames that take too long, for the developer"),
    ("--report", "Test this computer and write skald-report.html, nothing is sent"),
    ("--join ADDRESS", "Join a game of somebody else"),
    ("--host", "Let others join this game"),
    ("--server", "Run only a server, without a picture"),
    ("--name TEXT", "Name of the player, or of the server"),
    ("--password TEXT", "Password of the game to join or to host"),
    ("--port NUMBER", "UDP port for --host and --server"),
    ("--scene NAME", "Scene of --server"),
    ("--keep FILE", "What --server remembers, such as a ranking, stays in this file"),
    ("--local", "With --host and --server: only this computer can join"),
    ("--help", "Show this list"),
];

#[derive(Default, Debug, PartialEq)]
pub struct Launch {
    pub window: bool,
    pub mute: bool,
    pub hitches: bool,
    pub report: bool,
    pub server: bool,
    pub scene: Option<String>,
    pub keep: Option<PathBuf>,
    pub link: Link,
}
/// `None`: nur die Hilfe zeigen. Der Fehler ist ein fertiger Satz.
pub fn parse(words: impl Iterator<Item = String>) -> Result<Option<Launch>, String> {
    let mut l = Launch::default();
    let mut words = words;
    while let Some(w) = words.next() {
        let mut next = || words.next().ok_or_else(|| format!("Something is missing after '{w}'."));
        match w.as_str() {
            "--window" => l.window = true,
            "--mute" => l.mute = true,
            "--hitches" => l.hitches = true,
            "--report" => l.report = true,
            "--join" => l.link.join = Some(next()?),
            "--host" => l.link.host = true,
            "--server" => l.server = true,
            "--name" => l.link.name = next()?,
            "--password" => l.link.password = next()?,
            "--port" => {
                let p = next()?;
                l.link.port = Some(p.parse().map_err(|_| format!("'{p}' is not a port, it has to be 1 to 65535."))?);
            }
            "--scene" => l.scene = Some(next()?),
            "--keep" => l.keep = Some(next()?.into()),
            "--local" => l.link.local = true,
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("Unknown argument '{w}', only {} are allowed.", ARGS.map(|a| a.0).join(", "))),
        }
    }
    Ok(Some(l))
}
/// `name`: Programmdatei, so wie man sie aufruft
pub fn help(name: &str) -> String {
    let list: String = ARGS.iter().map(|(a, t)| format!("  {a:<17}{t}\n")).collect();
    format!("Usage: {name} [options]\n\n{list}")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn start(s: &str) -> Result<Option<Launch>, String> {
        parse(s.split_whitespace().map(String::from))
    }
    #[test]
    fn known_arguments() {
        assert_eq!(start(""), Ok(Some(Launch::default())));
        assert_eq!(start("--mute --window"), Ok(Some(Launch { window: true, mute: true, ..Default::default() })));
        assert_eq!((start("--help"), start("--mute -h")), (Ok(None), Ok(None)));
    }
    #[test]
    fn others_can_be_joined() {
        let l = start("--join 10.0.0.2 --name Ada").unwrap().unwrap();
        assert_eq!((l.link.join.as_deref(), &l.link.name[..]), (Some("10.0.0.2"), "Ada"));
        assert!(start("--join").unwrap_err().contains("--join") && start("--port x").unwrap_err().contains("port"));
    }
    #[test]
    fn unknown_arguments_are_refused() {
        for (s, bad) in [("--fullscreen", "--fullscreen"), ("--window windowed", "windowed"), ("--foo --help", "--foo")]
        {
            assert!(start(s).unwrap_err().contains(&format!("'{bad}'")), "{s}");
        }
    }
    #[test]
    fn help_names_every_argument() {
        assert!(ARGS.iter().all(|(a, t)| help("Game.exe").contains(a) && help("Game.exe").contains(t)));
    }
}

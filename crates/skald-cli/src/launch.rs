//! Womit ein ausgeliefertes Spiel gestartet werden darf: seine wenigen Angaben und ihre Hilfe.
use crate::link::Link;
use std::path::PathBuf;

const ARGS: [(&str, &str); 20] = [
    ("--window", "Play in a window instead of full screen"),
    ("--mute", "No sound"),
    ("--hitches", "Record frames that take too long, for the developer"),
    ("--report", "Test this computer and write skald-report.html, nothing is sent"),
    ("--out FILE", "Write the report of --report into this file instead"),
    ("--pictures N", "Pictures in the report, default 10"),
    ("--join ADDRESS", "Join a game of somebody else"),
    ("--watch", "With --join: only watch"),
    ("--host", "Let others join this game"),
    ("--server", "Run only a server, without a picture"),
    ("--name TEXT", "Name of the player, or of the server"),
    ("--password TEXT", "Password of the game to join or to host"),
    ("--port NUMBER", "UDP port for --host and --server"),
    ("--scene NAME", "Scene of --server"),
    ("--keep FILE", "What --server remembers, such as a ranking, stays in this file"),
    ("--local", "With --host and --server: only this computer can join"),
    ("--room", "With --host and --server: others join with a code instead of an address"),
    ("--relay ADDRESS", "Relay for that room, or for the code after --join"),
    ("--relay-only", "Tell nobody in the room the address of this computer"),
    ("--help", "Show this list"),
];
/// Was allein nichts bewirkt, und wozu es gehört
const NEEDS: [(&str, &str); 5] = [
    ("--out", "--report"),
    ("--pictures", "--report"),
    ("--watch", "--join"),
    ("--scene", "--server"),
    ("--keep", "--server"),
];

#[derive(Default, Debug, PartialEq)]
pub struct Launch {
    pub window: bool,
    pub mute: bool,
    pub hitches: bool,
    pub report: bool,
    pub out: Option<PathBuf>,
    pub pictures: Option<usize>,
    pub server: bool,
    pub scene: Option<String>,
    pub keep: Option<PathBuf>,
    pub link: Link,
}
/// `None`: nur die Hilfe zeigen. Der Fehler ist ein fertiger Satz.
pub fn parse(words: impl Iterator<Item = String>) -> Result<Option<Launch>, String> {
    let mut l = Launch::default();
    let (mut words, mut seen) = (words, vec![]);
    while let Some(w) = words.next() {
        let mut next = || words.next().ok_or_else(|| format!("Something is missing after '{w}'."));
        match w.as_str() {
            "--window" => l.window = true,
            "--mute" => l.mute = true,
            "--hitches" => l.hitches = true,
            "--report" => l.report = true,
            "--out" => l.out = Some(next()?.into()),
            "--pictures" => {
                let n = next()?;
                let some = n.parse::<usize>().ok().filter(|n| *n > 0);
                l.pictures = Some(some.ok_or_else(|| format!("'{n}' is not a number of pictures, 1 is the least."))?);
            }
            "--join" => l.link.join = Some(next()?),
            "--watch" => l.link.watch = true,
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
            "--room" => l.link.room = true,
            "--relay" => l.link.relay = Some(next()?),
            "--relay-only" => l.link.relay_only = true,
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("Unknown argument '{w}', only {} are allowed.", ARGS.map(|a| a.0).join(", "))),
        }
        seen.push(w);
    }
    let has = |a: &str| seen.iter().any(|w| w == a);
    if let Some((a, b)) = NEEDS.iter().find(|(a, b)| has(a) && !has(b)) {
        return Err(format!("'{a}' only works together with '{b}'."));
    }
    if has("--room") && !has("--host") && !has("--server") {
        return Err("'--room' only works together with '--host' or '--server'.".into());
    }
    if let Some(a) = ["--relay", "--relay-only"].iter().find(|a| has(a) && !has("--room") && !has("--join")) {
        return Err(format!("'{a}' only works together with '--room' or '--join'."));
    }
    if has("--join") && has("--host") {
        return Err("'--join' and '--host' do not go together, a game either joins or is joined.".into());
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
        let l = start("--server --room --relay r.example --relay-only").unwrap().unwrap();
        assert!(l.server && l.link.room && l.link.relay_only && l.link.relay.as_deref() == Some("r.example"));
        assert!(start("--join abcd-efgh-jkmn --relay r.example").is_ok());
        assert!(start("--join").unwrap_err().contains("--join") && start("--port x").unwrap_err().contains("port"));
    }
    #[test]
    fn a_report_goes_where_it_is_wanted() {
        let l = start("--report --out a/b.html --pictures 3").unwrap().unwrap();
        assert_eq!((l.report, l.out, l.pictures), (true, Some("a/b.html".into()), Some(3)));
        assert!(start("--report --pictures 0").unwrap_err().contains("'0'"));
    }
    #[test]
    fn what_would_do_nothing_is_named() {
        for (s, need) in [
            ("--out x.html", "--report"),
            ("--watch", "--join"),
            ("--scene arena --host", "--server"),
            ("--room", "--host"),
            ("--relay r --host", "--room"),
        ] {
            assert!(start(s).unwrap_err().contains(need), "{s}");
        }
        assert!(start("--join 10.0.0.2 --host").is_err() && start("--join 10.0.0.2 --watch").is_ok());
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

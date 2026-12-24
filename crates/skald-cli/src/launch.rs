//! Womit ein ausgeliefertes Spiel gestartet werden darf: seine wenigen Angaben und ihre Hilfe.
use crate::link::Link;
use skald_server::Opts;
use std::path::PathBuf;

const ARGS: [(&str, &str); 22] = [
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
    ("--players NUMBER", "Most players on --server, default is what the game allows"),
    ("--keep FILE", "What --server remembers, such as a ranking, stays in this file"),
    ("--world NAME", "The world stays: for --server a folder, for --host a name among the saved games"),
    ("--local", "With --host and --server: only this computer can join"),
    ("--room", "With --host and --server: others join with a code instead of an address"),
    ("--relay ADDRESS", "Relay for that room, or for the code after --join"),
    ("--relay-only", "Tell nobody in the room the address of this computer"),
    ("--help", "Show this list"),
];
/// Was allein nichts bewirkt, und wozu es gehört
const NEEDS: [(&str, &str); 6] = [
    ("--out", "--report"),
    ("--pictures", "--report"),
    ("--watch", "--join"),
    ("--scene", "--server"),
    ("--keep", "--server"),
    ("--players", "--server"),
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
    pub world: Option<String>,
    pub players: Option<usize>,
    pub link: Link,
}
impl Launch {
    /// Was `--server` davon wissen muss
    pub fn serve(self) -> Opts {
        let l = self.link;
        Opts {
            scene: self.scene,
            port: l.port,
            players: self.players,
            name: l.name,
            password: l.password,
            room: l.room,
            relay: l.relay,
            relay_only: l.relay_only,
            local: l.local,
            keep: self.keep,
            world: self.world.map(Into::into),
            ..Default::default()
        }
    }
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
            "--players" => {
                let n = next()?;
                let some = n.parse::<usize>().ok().filter(|n| *n > 0);
                l.players = Some(some.ok_or_else(|| format!("'{n}' is not a number of players, 1 is the least."))?);
            }
            "--keep" => l.keep = Some(next()?.into()),
            "--world" => l.world = Some(next()?),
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
    if let Some(a) = ["--join", "--host", "--report"].iter().find(|a| has(a) && has("--server")) {
        return Err(format!("'{a}' and '--server' do not go together, a server is only there for others."));
    }
    if let Some(a) = ["--room", "--world"].iter().find(|a| has(a) && !has("--host") && !has("--server")) {
        return Err(format!("'{a}' only works together with '--host' or '--server'."));
    }
    if has("--world") && has("--keep") {
        return Err("'--world' and '--keep' do not go together, a world keeps everything that --keep does.".into());
    }
    if has("--host") {
        l.link.world = l.world.take();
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
    fn a_server_is_only_there_for_others() {
        let l = start("--server --players 12 --keep s.json").unwrap().unwrap();
        assert_eq!((l.players, l.keep.clone()), (Some(12), Some("s.json".into())));
        let o = l.serve();
        assert_eq!((o.players, o.keep), (Some(12), Some("s.json".into())));
        for s in ["--server --join 10.0.0.2", "--host --server", "--server --players 0", "--host --players 3"] {
            assert!(start(s).is_err(), "{s}");
        }
    }
    #[test]
    fn a_world_stays_in_a_folder_or_under_a_name() {
        let l = start("--server --world w/one").unwrap().unwrap();
        assert_eq!((l.world.as_deref(), l.link.world), (Some("w/one"), None));
        let l = start("--world home --host").unwrap().unwrap();
        assert_eq!((l.world, l.link.world.as_deref()), (None, Some("home")));
        for s in ["--world w", "--world w --join 10.0.0.2", "--server --world w --keep s.json"] {
            assert!(start(s).is_err(), "{s}");
        }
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
        let h = help("Game.exe");
        assert!(ARGS.iter().all(|(a, t)| h.contains(a) && h.contains(t)));
    }
}

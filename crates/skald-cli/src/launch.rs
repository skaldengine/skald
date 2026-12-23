//! Womit ein ausgeliefertes Spiel gestartet werden darf: seine wenigen Angaben und ihre Hilfe.

const ARGS: [(&str, &str); 5] = [
    ("--window", "Play in a window instead of full screen"),
    ("--mute", "No sound"),
    ("--hitches", "Record frames that take too long, for the developer"),
    ("--report", "Test this computer and write skald-report.html, nothing is sent"),
    ("--help", "Show this list"),
];

#[derive(Default, Debug, PartialEq)]
pub struct Launch {
    pub window: bool,
    pub mute: bool,
    pub hitches: bool,
    pub report: bool,
}
/// `None`: nur die Hilfe zeigen. Der Fehler ist ein fertiger Satz.
pub fn parse(words: impl Iterator<Item = String>) -> Result<Option<Launch>, String> {
    let mut l = Launch::default();
    for w in words {
        match w.as_str() {
            "--window" => l.window = true,
            "--mute" => l.mute = true,
            "--hitches" => l.hitches = true,
            "--report" => l.report = true,
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("Unknown argument '{w}', only {} are allowed.", ARGS.map(|a| a.0).join(", "))),
        }
    }
    Ok(Some(l))
}
/// `name`: Programmdatei, so wie man sie aufruft
pub fn help(name: &str) -> String {
    let list: String = ARGS.iter().map(|(a, t)| format!("  {a:<11}{t}\n")).collect();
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

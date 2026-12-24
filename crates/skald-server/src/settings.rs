//! Eine Datei mit den Angaben eines Servers. Ein Dienst liest sie bei jedem Start, und ein Passwort darin sieht niemand
//! in der Liste der laufenden Programme.
use crate::Opts;
use anyhow::{Context, Result};
use std::path::Path;

pub fn read(p: &Path) -> Result<Opts> {
    let t = std::fs::read_to_string(p).with_context(|| format!("--settings: {} cannot be read", p.display()))?;
    parse(&t).with_context(|| format!("--settings: {}", p.display()))
}
fn parse(t: &str) -> Result<Opts> {
    Ok(toml::from_str(t)?)
}

#[test]
fn the_file_knows_the_same_names_as_the_command_line() {
    let o = parse("name = 'My village'\nplayers = 60\nworld = '/srv/w'\nrelay_only = true\n").unwrap();
    assert_eq!((&o.name[..], o.players, o.relay_only), ("My village", Some(60), true));
    assert!(parse("plyers = 3").unwrap_err().to_string().contains("plyers"));
    // Die Datei, die `skald build --server linux` mitgibt, gilt so, wie sie ist
    let own = include_str!("../service/settings.toml").replace("{port}", "7461");
    assert_eq!(parse(&own).unwrap(), Opts::default());
    let all: Vec<_> = own.lines().filter_map(|l| l.strip_prefix("# ")).filter(|l| l.contains(" = ")).collect();
    let o = parse(&all.join("\n")).unwrap();
    assert!(o.players.is_some() && o.port.is_some() && !o.name.is_empty() && !o.password.is_empty() && o.room);
}

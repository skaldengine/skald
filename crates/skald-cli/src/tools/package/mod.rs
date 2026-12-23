//! `skald package`: Pakete auflisten, anlegen, in ein Spiel aufnehmen und für sich allein prüfen.
mod new;
mod trial;

use anyhow::{Context, Result, ensure};
use clap::Subcommand;
use skald_packages::{Package, Packages, all_in, homes};
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub enum Cmd {
    /// Packages of this project and the games that use them
    List,
    /// Create packages/<name>: a small package that works, to begin from
    New { name: String },
    /// Write a package into game.toml of the game, with its present version
    Add { name: String },
    /// Check a package alone: files, example scenes, and the bots that play them
    Check { name: String },
}

pub fn run(root: &Path, game: &str, c: &Cmd) -> Result<()> {
    match c {
        Cmd::List => list(root),
        Cmd::New { name } => new::create(root, name),
        Cmd::Add { name } => add(root, game, name),
        Cmd::Check { name } => trial::run(root, name),
    }
}
/// Alle Spiele des Projekts
fn games(root: &Path) -> Vec<PathBuf> {
    let dirs = std::fs::read_dir(root.join("games")).into_iter().flatten().flatten().map(|d| d.path());
    let mut v: Vec<PathBuf> = dirs.filter(|d| d.join("game.toml").exists()).collect();
    v.sort();
    v
}
fn name(d: &Path) -> String {
    d.file_name().unwrap_or_default().to_string_lossy().into_owned()
}
/// Namen der Pakete, die `game.toml` nennt
fn wanted(game: &Path) -> Result<Vec<String>> {
    let f = game.join("game.toml");
    let t: toml::Table = std::fs::read_to_string(&f)?.parse().with_context(|| format!("error in {}", f.display()))?;
    Ok(t.get("packages").and_then(|p| p.as_table()).map(|p| p.keys().cloned().collect()).unwrap_or_default())
}
fn list(root: &Path) -> Result<()> {
    let games = games(root);
    let used: Vec<(String, Vec<String>)> = games.iter().map(|g| Ok((name(g), wanted(g)?))).collect::<Result<_>>()?;
    let mut any = false;
    let shared = (root.join("packages"), None);
    for (home, own) in std::iter::once(shared).chain(games.iter().map(|g| (g.join("packages"), Some(name(g))))) {
        for p in all_in(&home) {
            any = true;
            let p = p?;
            let who = |u: &&(String, Vec<String>)| u.1.contains(&p.info.name) && own.as_ref().is_none_or(|o| *o == u.0);
            let users: Vec<&str> = used.iter().filter(who).map(|u| u.0.as_str()).collect();
            let users =
                if users.is_empty() { "nobody uses it".into() } else { format!("used by {}", users.join(", ")) };
            let place = own.as_ref().map_or(String::new(), |g| format!(", only in {g}"));
            println!(
                "{:<16} {:<8} {}\n{:25} {users}{place}",
                p.info.name,
                p.info.version.to_string(),
                p.info.about,
                ""
            );
        }
    }
    if !any {
        println!("There are no packages yet. 'skald package new <name>' creates one in packages/");
    }
    Ok(())
}
/// Eine Zeile in `[packages]`, alles andere bleibt, wie es ist
fn add(root: &Path, game: &str, name: &str) -> Result<()> {
    let dir = root.join("games").join(game);
    let f = dir.join("game.toml");
    let text = std::fs::read_to_string(&f).with_context(|| format!("{} is missing", f.display()))?;
    ensure!(!wanted(&dir)?.iter().any(|n| n == name), "{} already names '{name}'", f.display());
    let home = homes(root, &dir).into_iter().find(|h| h.join(name).join("package.toml").exists());
    let home = home.with_context(|| {
        format!("There is no package '{name}'. Put it into packages/{name}/, or create one: skald package new {name}")
    })?;
    let v = Package::read(&home.join(name))?.info.version;
    let new = entered(&text, &format!("{name} = \"{}.{}\"", v.0[0], v.0[1]));
    let packages = new.parse::<toml::Table>().ok().and_then(|t| t.get("packages")?.clone().try_into().ok());
    let packages =
        packages.with_context(|| format!("[packages] in {} cannot be extended, do it by hand", f.display()))?;
    // Erst schreiben, wenn auch alles da ist, was das Paket selbst braucht
    Packages::load(root, &dir, &packages)?;
    std::fs::write(&f, new)?;
    println!("{game} now uses {name} {v}. What it brings: {}", home.join(name).join("README.md").display());
    Ok(())
}
fn entered(text: &str, line: &str) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<&str> = text.lines().collect();
    match out.iter().position(|l| l.split('#').next().unwrap_or("").trim() == "[packages]") {
        Some(i) => out.insert(i + 1, line),
        None => out.extend(["", "[packages]", line]),
    }
    out.join(end) + end
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_line_is_added() {
        let new = entered("title = \"A\" # x\n", "lamps = \"1.2\"");
        assert_eq!(new, "title = \"A\" # x\n\n[packages]\nlamps = \"1.2\"\n");
        let two = entered("[packages] # shared\r\na = \"1\"\r\n[save]\r\n", "b = \"2.0\"");
        assert_eq!(two, "[packages] # shared\r\nb = \"2.0\"\r\na = \"1\"\r\n[save]\r\n");
    }
}

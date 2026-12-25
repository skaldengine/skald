use anyhow::{Context, Result, bail, ensure};
use skald_edit::merge_texts;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const PLACES: &[&str] = &["scenes/**/*.toml", "prefabs/**/*.toml"];

#[derive(clap::Args)]
pub struct Opts {
    #[arg(
        long,
        conflicts_with = "base",
        help = "Let git use this for the scenes and prefabs of the game you are in, once per clone"
    )]
    pub install: bool,
    #[arg(
        required_unless_present = "install",
        requires = "theirs",
        help = "The file both sides started from, %O in git"
    )]
    base: Option<PathBuf>,
    #[arg(help = "One side, %A in git. The result is written here")]
    ours: Option<PathBuf>,
    #[arg(help = "The other side, %B in git")]
    theirs: Option<PathBuf>,
    #[arg(help = "Name of the file in the repository, %P in git")]
    path: Option<String>,
}
pub fn run(o: &Opts) -> Result<()> {
    let (Some(base), Some(ours), Some(theirs)) = (&o.base, &o.ours, &o.theirs) else {
        bail!("skald merge-file needs three files: BASE OURS THEIRS")
    };
    let name = o.path.as_deref().unwrap_or("this file");
    let conflicts = merge([base, ours, theirs])?;
    if conflicts.is_empty() {
        return Ok(());
    }
    eprintln!("{name}: choose between the marked parts, then 'skald check'\n  {}", conflicts.join("\n  "));
    std::process::exit(1);
}
fn merge(files: [&PathBuf; 3]) -> Result<Vec<String>> {
    let read = |p: &PathBuf| std::fs::read_to_string(p).with_context(|| format!("{} cannot be read", p.display()));
    let [base, ours, theirs] = files;
    match merge_texts("scenes/merged.toml", &read(base)?, &read(ours)?, &read(theirs)?) {
        Ok(m) => {
            skald_edit::write(ours, &m.text)?;
            Ok(m.conflicts)
        }
        Err(e) => {
            log::warn!("merged line by line, because one side cannot be read: {e:#}");
            by_lines(files)
        }
    }
}
fn by_lines([base, ours, theirs]: [&PathBuf; 3]) -> Result<Vec<String>> {
    let done = Command::new("git").arg("merge-file").args([ours, base, theirs]).status().context("git is missing")?;
    match done.code() {
        Some(0) => Ok(vec![]),
        Some(1..=127) => Ok(vec!["merged line by line, because one side is not valid TOML".into()]),
        _ => bail!("git merge-file failed, {} is as it was", ours.display()),
    }
}
pub fn install(game: &Path) -> Result<()> {
    let program = std::env::current_exe()?.display().to_string().replace('\\', "/");
    let driver = format!("\"{program}\" merge-file %O %A %B %P");
    for (key, value) in [("name", "Skald: objects stay whole"), ("driver", driver.as_str())] {
        let key = format!("merge.skald.{key}");
        let done = Command::new("git").current_dir(game).args(["config", &key, value]).status();
        ensure!(
            done.context("git is missing")?.success(),
            "{} is not in a git repository. Create one first: git init",
            game.display()
        );
    }
    let file = game.join(".gitattributes");
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    std::fs::write(&file, with_places(&old))?;
    println!(
        "Git now merges scenes and prefabs of this game object by object, in this clone. Commit {}, and run this once \
         in every other clone",
        file.display()
    );
    Ok(())
}
fn with_places(old: &str) -> String {
    let mut text = old.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for place in PLACES {
        let line = format!("{place} merge=skald");
        if !old.lines().any(|l| l.trim() == line) {
            text += &format!("{line}\n");
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_merges_with_the_driver() {
        let dir = std::env::temp_dir().join(format!("skald-merge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let files = ["base", "ours", "theirs"].map(|n| dir.join(n));
        let car = "[[object]]\nname = \"car\"\nmodel = \"car\"\npos = [1, 0, 0]\n";
        let run = |sides: [&str; 3]| {
            files.iter().zip(sides).for_each(|(f, text)| std::fs::write(f, text).unwrap());
            let conflicts = merge([&files[0], &files[1], &files[2]]).unwrap();
            (conflicts.len(), std::fs::read_to_string(&files[1]).unwrap())
        };
        let (one, two) = (car.replace("[1,", "[2,"), car.replace("\"car\"\np", "\"van\"\np"));
        assert_eq!(run([car, &one, &two]), (0, one.replace("\"car\"\np", "\"van\"\np")));
        assert_eq!(run([car, &one, &car.replace("[1,", "[3,")]).0, 1);
        let broken = car.replace("[1, 0, 0]", "[1, 0");
        assert_eq!(run([car, car, &broken]), (0, broken));
        std::fs::remove_dir_all(&dir).ok();
    }
    #[test]
    fn lines_of_git_are_added_once() {
        let once = with_places("*.png binary");
        assert_eq!(once, "*.png binary\nscenes/**/*.toml merge=skald\nprefabs/**/*.toml merge=skald\n");
        assert_eq!(with_places(&once), once);
    }
}

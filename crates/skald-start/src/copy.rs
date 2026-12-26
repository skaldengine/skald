use crate::{NewGame, names::title, with_id, within};
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

pub const LEFT_OUT: [&str; 5] = ["package.toml", "packages.lock", "CHANGELOG.md", "LICENSE", "picture.jpg"];
const MADE: [&str; 2] = ["cache", "dist"];
const GAME: &str = "game.toml";
const README: &str = "README.md";

impl NewGame {
    pub fn copy(&self, from: &Path) -> Result<()> {
        let info = fs::read_to_string(from.join(GAME))
            .with_context(|| format!("there is no {GAME} in {}, so it is no game", from.display()))?;
        let old = title_of(&info)?;
        within(&self.dir, || {
            copy(from, &self.dir, &self.name, &old)?;
            self.extras()
        })
    }
}

fn copy(from: &Path, to: &Path, name: &str, old: &str) -> Result<()> {
    let new = title(name);
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let file = entry.file_name();
        let shown = file.to_string_lossy();
        let stays = LEFT_OUT.contains(&&*shown) || MADE.contains(&&*shown) || shown.starts_with('.');
        if !stays {
            take(&entry.path(), &to.join(&file), &|path, text| retitle(path, text, old, &new))?;
        }
    }
    let info = fs::read_to_string(to.join(GAME))?;
    fs::write(to.join(GAME), own(&info, name))?;
    Ok(())
}
type Change<'a> = &'a dyn Fn(&Path, &str) -> Option<String>;

fn take(from: &Path, to: &Path, change: Change) -> Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            take(&entry.path(), &to.join(entry.file_name()), change)?;
        }
        return Ok(());
    }
    let bytes = fs::read(from).with_context(|| format!("{} cannot be read", from.display()))?;
    let changed = std::str::from_utf8(&bytes).ok().and_then(|text| change(from, text));
    fs::write(to, changed.map_or(bytes, String::into_bytes))?;
    Ok(())
}
fn title_of(info: &str) -> Result<String> {
    let info: toml::Table = info.parse().with_context(|| format!("error in {GAME}"))?;
    let title = info.get("title").and_then(|t| t.as_str()).unwrap_or_default();
    ensure!(!title.is_empty(), "{GAME} of the example has no title");
    Ok(title.into())
}
fn retitle(path: &Path, text: &str, old: &str, new: &str) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if name == README {
        let rest = text.strip_prefix(&format!("# {old}")).filter(|rest| rest.starts_with(['\n', '\r']))?;
        return Some(format!("# {new}{rest}"));
    }
    let quoted = |t: &str| format!("\"{t}\"");
    if name == GAME {
        return Some(text.replacen(&quoted(old), &quoted(new), 1));
    }
    let is_script = name.ends_with(".luau");
    (is_script && text.contains(&quoted(old))).then(|| text.replace(&quoted(old), &quoted(new)))
}
fn own(info: &str, name: &str) -> String {
    let info = info.replace("\r\n", "\n");
    let mut top = true;
    let mut kept = String::with_capacity(info.len());
    for line in info.lines() {
        top &= !line.starts_with('[');
        let key = line.split('=').next().unwrap_or_default().trim();
        if !(top && ["engine", "id"].contains(&key)) {
            kept += line;
            kept.push('\n');
        }
    }
    format!("engine = \"{}\"\n{}", skald_files::RELEASE, with_id(&kept, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &str = "engine = \"0.1.0\"\ntitle = \"The Garden\"  # on the window\nid = \"garden\"\nstart = \"start\"\n\n\
                        [window]\nid = \"stays\"\n";

    #[test]
    fn a_copy_of_an_example_is_a_game_of_its_own() {
        let base = std::env::temp_dir().join(format!("skald-copy-{}", std::process::id()));
        fs::remove_dir_all(&base).ok();
        let from = base.join("examples/garden");
        let put = |path: &str, bytes: &[u8]| {
            fs::create_dir_all(from.join(path).parent().unwrap()).unwrap();
            fs::write(from.join(path), bytes).unwrap();
        };
        put(GAME, INFO.as_bytes());
        put(README, b"# The Garden\n\nThe Garden has keys.\n");
        put("scripts/start.luau", b"banner(\"The Garden\")\nsay(\"Welcome to The Garden\")\n");
        put("scripts/bed.luau", b"return {}\r\n");
        put("models/stone.skraw", &[0xff, 0, 0xfe]);
        for file in LEFT_OUT {
            put(file, b"of the example");
        }
        put("cache/dev/look.png", b"old");
        put(".gitignore", b"/mine\n");

        let at = base.join("mine");
        fs::create_dir_all(&at).unwrap();
        let new = NewGame::at(&at, "my_garden").unwrap();
        new.copy(&from).unwrap();
        let read = |path: &str| fs::read_to_string(new.dir.join(path)).unwrap();
        let info: toml::Table = read(GAME).parse().unwrap();
        assert_eq!(info["title"].as_str(), Some("My garden"));
        assert_eq!(info["engine"].as_str(), Some(skald_files::RELEASE));
        assert!(info["id"].as_str().unwrap().starts_with("my_garden-"));
        assert_eq!(info["window"]["id"].as_str(), Some("stays"));
        assert!(read(GAME).contains("# on the window"));
        assert_eq!(read(README), "# My garden\n\nThe Garden has keys.\n");
        assert_eq!(read("scripts/start.luau"), "banner(\"My garden\")\nsay(\"Welcome to The Garden\")\n");
        assert_eq!(read("scripts/bed.luau"), "return {}\r\n");
        assert_eq!(fs::read(new.dir.join("models/stone.skraw")).unwrap(), [0xff, 0, 0xfe]);
        assert!(LEFT_OUT.iter().chain(&["cache"]).all(|f| !new.dir.join(f).exists()));
        assert!(read(".gitignore").contains("/cache") && read("AGENTS.md").len() > 100);
        assert!(new.copy(&from).unwrap_err().to_string().contains("already exists"));

        let other = NewGame::at(&at, "other").unwrap();
        let why = format!("{:#}", other.copy(&base).unwrap_err());
        assert!(why.contains("it is no game") && !other.dir.exists(), "{why}");
        fs::remove_dir_all(base).ok();
    }
}

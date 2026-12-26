use crate::tools::package::{self, source::Source};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_core::files;
use skald_editor::projects::examples::Example as Shown;
use skald_packages::{
    Manifest,
    manifest::{Kind, skald},
    valid_name,
};
use skald_start::NewGame;
use std::path::{Path, PathBuf};

pub struct Wanted<'a> {
    pub what: &'a str,
    pub untested: bool,
}
pub struct Taken {
    pub new: NewGame,
    pub about: String,
    pub scene: String,
}

pub fn take(source: &dyn Source, at: &Path, name: Option<&str>, wanted: &Wanted, say: &dyn Fn(&str)) -> Result<Taken> {
    let own = Some(wanted.what).filter(|what| is_folder(what)).map(|what| at.join(what));
    let (new, from) = match own {
        Some(from) => {
            let info = info(&from)?;
            if let Some(w) = info.needs.get("skald").filter(|w| !w.takes(skald())) {
                say(&format!("The example {} was made for Skald {w}, this is {}", info.name, skald()));
            }
            (NewGame::at(at, name.unwrap_or(&info.name))?, from)
        }
        None => {
            let what = wanted.what;
            ensure!(valid_name(what), "'{what}' cannot be an example. Which ones there are: skald new --list");
            let new = NewGame::at(at, name.unwrap_or(what))?;
            (new, package::example(source, what, wanted.untested, say)?)
        }
    };
    let about = info(&from)?.about;
    say(&format!("Creating {} …", new.dir.display()));
    new.copy(&from)?;
    let game: toml::Table = toml::from_str(&files::read_to_string(new.dir.join("game.toml"))?)?;
    let scene = game.get("start").and_then(|s| s.as_str()).unwrap_or("start").into();
    Ok(Taken { new, about, scene })
}
fn is_folder(what: &str) -> bool {
    what.contains(['/', '\\']) || what.starts_with('.') || Path::new(what).is_absolute()
}
fn info(dir: &Path) -> Result<Manifest> {
    let file = dir.join("package.toml");
    let text = files::read_to_string(&file).with_context(|| {
        format!("there is no example in {}, an example has a package.toml beside its game.toml", dir.display())
    })?;
    Manifest::of(&text, &Kind::Example).with_context(|| format!("error in {}", file.display()))
}
pub fn listed(source: Result<impl Source>) -> Value {
    match source.and_then(|s| package::examples(&s, false)) {
        Ok((all, warnings)) => json!({ "examples": all, "warnings": warnings }),
        Err(e) => json!({"examples": [], "warnings": [format!("the examples cannot be listed: {e:#}")]}),
    }
}
pub fn look(home: &Path, pictures: bool) -> Result<(Vec<Shown>, Vec<String>)> {
    let (all, warnings) = package::examples(&package::online(home)?, pictures)?;
    let shown = all.into_iter().map(|e| Shown {
        name: e.name,
        title: e.title,
        about: e.about,
        picture: e.picture,
        why_not: e.why_not,
    });
    Ok((shown.collect(), warnings))
}
pub fn fetch(home: &Path, at: &Path, name: &str, what: &str, say: &dyn Fn(&str)) -> Result<PathBuf> {
    let source = package::online(home)?;
    Ok(take(&source, at, Some(name), &Wanted { what, untested: false }, say)?.new.dir)
}

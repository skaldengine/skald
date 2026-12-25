use super::Chord;
use crate::buttons::Context;
use anyhow::{Context as _, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

const BUILT_IN: &[(&str, &str)] = &[("unity", include_str!("unity.toml")), ("skald", include_str!("skald.toml"))];
pub const USUAL: &str = "unity";

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum Chords {
    One(String),
    Many(Vec<String>),
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    title: String,
    #[serde(default)]
    keys: BTreeMap<String, BTreeMap<String, Chords>>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Profile {
    pub title: String,
    pub keys: Vec<(Context, String, Vec<Chord>)>,
}
impl Profile {
    pub fn parse(text: &str) -> Result<Self> {
        let file: File = toml::from_str(text)?;
        let mut keys = vec![];
        for (window, list) in file.keys {
            let context = Context::ALL.into_iter().find(|c| c.id() == window).with_context(|| {
                let all: Vec<_> = Context::ALL.iter().map(|c| c.id()).collect();
                format!("there are no keys for '{window}', use one of {}", all.join(", "))
            })?;
            for (command, chords) in list {
                let chords = match chords {
                    Chords::One(c) => vec![c],
                    Chords::Many(c) => c,
                };
                let chords = chords.iter().filter(|c| !c.is_empty()).map(|c| {
                    Chord::parse(c).ok_or_else(|| anyhow!("'{command}' has the key '{c}', which does not exist"))
                });
                let chords = chords.collect::<Result<Vec<Chord>>>()?;
                keys.push((context, command, chords));
            }
        }
        Ok(Self { title: file.title, keys })
    }
    pub fn text(&self) -> String {
        let mut keys: BTreeMap<String, BTreeMap<String, Chords>> = BTreeMap::new();
        for (context, command, chords) in &self.keys {
            let mut names: Vec<String> = chords.iter().map(Chord::name).collect();
            let chords =
                if names.len() < 2 { Chords::One(names.pop().unwrap_or_default()) } else { Chords::Many(names) };
            keys.entry(context.id().into()).or_default().insert(command.clone(), chords);
        }
        toml::to_string(&File { title: self.title.clone(), keys }).unwrap_or_default()
    }
}

pub fn list(own: &Path) -> Vec<(String, String)> {
    let built_in = BUILT_IN.iter().map(|(id, _)| id.to_string());
    let files = std::fs::read_dir(own).into_iter().flatten().flatten().map(|f| f.path());
    let mut mine: Vec<String> = files
        .filter(|f| f.extension().is_some_and(|e| e == "toml"))
        .filter_map(|f| f.file_stem()?.to_str().map(str::to_string))
        .filter(|id| !is_built_in(id))
        .collect();
    mine.sort();
    built_in.chain(mine).filter_map(|id| load(own, &id).ok().map(|p| (id, p.title))).collect()
}
pub fn is_built_in(id: &str) -> bool {
    BUILT_IN.iter().any(|(name, _)| *name == id)
}
pub fn load(own: &Path, id: &str) -> Result<Profile> {
    if let Some((_, text)) = BUILT_IN.iter().find(|(name, _)| *name == id) {
        return Profile::parse(text);
    }
    let file = path(own, id)?;
    let text = std::fs::read_to_string(&file).with_context(|| format!("there are no shortcuts named '{id}'"))?;
    Profile::parse(&text).with_context(|| file.display().to_string())
}
pub fn save(own: &Path, title: &str, keys: Vec<(Context, String, Vec<Chord>)>) -> Result<String> {
    let id = title.trim().to_lowercase().replace(' ', "_");
    let file = path(own, &id)?;
    if is_built_in(&id) {
        bail!("'{id}' belongs to the editor, choose another name");
    }
    let text = Profile { title: title.trim().into(), keys }.text();
    crate::files::write(&file, text.as_bytes())?;
    Ok(id)
}
fn path(own: &Path, id: &str) -> Result<PathBuf> {
    let good = !id.is_empty() && id.chars().all(|c| c.is_alphanumeric() || "_-".contains(c));
    if !good {
        bail!("'{id}' is no name for a file, use letters, digits, _ and -");
    }
    Ok(own.join(format!("{id}.toml")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_profile_reads_back() {
        for (id, text) in BUILT_IN {
            let p = Profile::parse(text).unwrap_or_else(|e| panic!("{id}: {e:#}"));
            assert_eq!(Profile::parse(&p.text()).unwrap(), p, "{id}");
        }
    }
    #[test]
    fn mistakes_are_named() {
        let fault = |t: &str| format!("{:#}", Profile::parse(t).unwrap_err());
        assert!(fault("title = 'x'\n[keys.kitchen]\n'edit.copy' = 'C'").contains("no keys for 'kitchen'"));
        assert!(fault("title = 'x'\n[keys.scene]\n'edit.copy' = 'Nose'").contains("'edit.copy' has the key 'Nose'"));
    }
    #[test]
    fn names_cannot_leave_the_folder() {
        let dir = Path::new("nowhere");
        for bad in ["../x", "a/b", "", "a.b", "unity"] {
            assert!(save(dir, bad, vec![]).is_err(), "{bad}");
        }
    }
}

use crate::dev;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_edit::{Before, actions::Args};
use skald_editor::review::{How, Touched};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub const NAME: &str = "witness";
const TEXTS: [&str; 8] = ["toml", "luau", "lua", "slang", "md", "txt", "csv", "json"];
const LARGEST: u64 = 2_000_000;

#[derive(Default, Serialize, Deserialize)]
pub struct Told {
    pub begins: bool,
    pub accepted: bool,
    pub label: String,
    pub texts: Vec<Before>,
    pub others: Vec<Touched>,
}
#[derive(PartialEq)]
struct Seen {
    len: u64,
    time: Option<SystemTime>,
    text: Option<String>,
}
type All = BTreeMap<String, Seen>;

pub struct Witness {
    root: Workspace,
    game: PathBuf,
    label: String,
    accepted: bool,
    before: Option<All>,
}
impl Witness {
    pub fn begin(root: &Workspace, game: &str, label: String, accepted: bool) -> Result<Self> {
        say(root, Told { begins: true, accepted, label: label.clone(), ..Told::default() })?;
        let game = root.game(game);
        let before = Some(look(&game));
        Ok(Self { root: root.clone(), game, label, accepted, before })
    }
    pub fn end(mut self) -> Result<Value> {
        self.tell()
    }
    fn tell(&mut self) -> Result<Value> {
        let Some(before) = self.before.take() else { return Ok(Value::Null) };
        let (texts, others) = compare(before, &look(&self.game));
        let label = std::mem::take(&mut self.label);
        say(&self.root, Told { begins: false, accepted: self.accepted, label, texts, others })
    }
}
impl Drop for Witness {
    fn drop(&mut self) {
        if let Err(e) = self.tell() {
            log::warn!("The editor does not know who changed this: {e:#}");
        }
    }
}
fn say(root: &Workspace, told: Told) -> Result<Value> {
    dev::ask(root, NAME, Args::from(json!(told)).0)
}
fn look(game: &Path) -> All {
    let mut all = All::new();
    deeper(game, game, &mut all);
    all
}
fn deeper(game: &Path, dir: &Path, all: &mut All) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let Ok(about) = entry.metadata() else { continue };
        if !Workspace::is_source(game, &path) {
            continue;
        }
        if about.is_dir() {
            deeper(game, &path, all);
            continue;
        }
        let Ok(name) = path.strip_prefix(game) else { continue };
        let is_text = path.extension().is_some_and(|e| TEXTS.iter().any(|t| e.eq_ignore_ascii_case(t)));
        let text = (is_text && about.len() < LARGEST).then(|| fs::read_to_string(&path).ok()).flatten();
        let seen = Seen { len: about.len(), time: about.modified().ok(), text };
        all.insert(name.to_string_lossy().replace('\\', "/"), seen);
    }
}
fn compare(before: All, now: &All) -> (Vec<Before>, Vec<Touched>) {
    let (mut texts, mut others) = (vec![], vec![]);
    for (file, seen) in now.iter().filter(|(file, _)| !before.contains_key(*file)) {
        match seen.text {
            Some(_) => texts.push((file.clone(), None)),
            None => others.push((file.clone(), How::New)),
        }
    }
    for (file, was) in before {
        let is = now.get(&file);
        match (was.text, is) {
            (Some(old), Some(Seen { text: Some(new), .. })) if old == *new => {}
            (Some(old), _) => texts.push((file, Some(old))),
            (None, None) => others.push((file, How::Gone)),
            (None, Some(is)) if (was.len, was.time) != (is.len, is.time) => others.push((file, How::Changed)),
            _ => {}
        }
    }
    (texts, others)
}

#[test]
fn a_witness_sees_what_became_new_other_and_less() {
    let d = std::env::temp_dir().join(format!("skald_witness_{}", std::process::id()));
    fs::remove_dir_all(&d).ok();
    ["models", "scenes", "cache"].iter().for_each(|f| fs::create_dir_all(d.join(f)).unwrap());
    let write = |file: &str, text: &str| fs::write(d.join(file), text).unwrap();
    write("game.toml", "title = \"a\"\n");
    write("scenes/a.toml", "x = 1\n");
    write("scenes/same.toml", "x = 1\n");
    write("models/old.skraw", "1");
    write("models/box.skraw", "1");
    let before = look(&d);
    write("scenes/a.toml", "x = 2\n");
    write("scenes/same.toml", "x = 1\n");
    write("scenes/b.toml", "y = 1\n");
    write("models/new.skraw", "1");
    write("models/box.skraw", "123");
    write("cache/seen.toml", "z = 1\n");
    ["game.toml", "models/old.skraw"].iter().for_each(|f| fs::remove_file(d.join(f)).unwrap());
    let (texts, others) = compare(before, &look(&d));
    let text = |file: &str, old: Option<&str>| (file.to_string(), old.map(String::from));
    let all = [
        text("scenes/b.toml", None),
        text("game.toml", Some("title = \"a\"\n")),
        text("scenes/a.toml", Some("x = 1\n")),
    ];
    assert_eq!(texts, all);
    let other = |file: &str, how: How| (format!("models/{file}.skraw"), how);
    assert_eq!(others, [other("new", How::New), other("box", How::Changed), other("old", How::Gone)]);
    fs::remove_dir_all(d).ok();
}

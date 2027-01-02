use super::Opts;
use crate::names::name_ok;
use anyhow::{Context, Result, ensure};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};

const FILE: &str = "imports.toml";
const HEAD: &str = "# Written by `skald import`: what came from which file. It keeps your own changes in materials.toml \
                    when you import a file again.\n\n";

#[derive(Default, Serialize, Deserialize)]
pub struct Record {
    pub file: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub place: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub models: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub materials: BTreeMap<String, toml::Table>,
}
pub type All = BTreeMap<String, Record>;

impl Record {
    pub fn set(&mut self, dir: &Path, o: &Opts) {
        (self.file, self.place, self.args) = (way(dir, &o.file), place(dir, &o.file), o.args(dir));
    }
    pub fn is_from(&self, dir: &Path, file: &Path) -> bool {
        let (new, at) = (way(dir, file), place(dir, file));
        let same = stem(&self.file) == stem(&new);
        match self.place.is_empty() {
            true => same && at.is_empty() || !dir.join(&self.file).exists(),
            false => same && (at.is_empty() || at == self.place),
        }
    }
    pub fn whence(&self) -> String {
        let far = if self.place.is_empty() { "" } else { " in another folder" };
        format!("{}{far}", self.file)
    }
}
fn stem(way: &str) -> String {
    let s = Path::new(way).with_extension("").to_string_lossy().into_owned();
    if cfg!(windows) { s.to_lowercase() } else { s }
}

pub fn load(dir: &Path) -> Result<All> {
    let p = dir.join(FILE);
    if !p.exists() {
        return Ok(All::new());
    }
    toml::from_str(&std::fs::read_to_string(&p)?)
        .with_context(|| format!("{} has an error, fix that first", p.display()))
}
pub fn save(dir: &Path, all: &All) -> Result<()> {
    skald_edit::write(&dir.join(FILE), &format!("{HEAD}{}", toml::to_string(all)?))
}
pub fn came_from(dir: &Path, name: &str, file: &str, place: &str) -> Result<()> {
    let mut all = load(dir)?;
    let Some(record) = all.get_mut(name) else { return Ok(()) };
    (record.file, record.place) = (file.into(), place.into());
    save(dir, &all)
}
fn whole(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or(p.into())
}
fn shared<'a>(a: &'a Path, b: &Path) -> Option<Vec<Component<'a>>> {
    let same = a.components().zip(b.components()).take_while(|(x, y)| x == y);
    let v: Vec<Component> = same.map(|s| s.0).collect();
    v.iter().any(|c| matches!(c, Component::Normal(_))).then_some(v)
}
fn place(dir: &Path, file: &Path) -> String {
    let file = whole(file);
    if shared(&whole(dir), &file).is_some() {
        return String::new();
    }
    let at = file.parent().unwrap_or(&file).to_string_lossy();
    let at = if cfg!(windows) { at.to_lowercase() } else { at.into_owned() };
    super::ours::sum(&at)[..8].to_string()
}
pub fn way(dir: &Path, file: &Path) -> String {
    let (a, b) = (whole(dir), whole(file));
    let Some(shared) = shared(&a, &b) else {
        return file.file_name().unwrap_or_default().to_string_lossy().into_owned();
    };
    let up = std::iter::repeat_n("..".to_string(), a.components().count() - shared.len());
    let down = b.components().skip(shared.len()).map(|c| c.as_os_str().to_string_lossy().into_owned());
    up.chain(down).collect::<Vec<_>>().join("/")
}

#[derive(Parser)]
struct Line {
    #[command(flatten)]
    o: Opts,
}
pub fn again(dir: &Path, o: &Opts) -> Result<Option<Opts>> {
    let name = o.file.to_string_lossy();
    if o.file.exists() || !name_ok(&name) {
        return Ok(None);
    }
    repeat(dir, &name, o).map(Some)
}
pub fn repeat(dir: &Path, name: &str, o: &Opts) -> Result<Opts> {
    let all = load(dir)?;
    let known = || all.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
    let r = all.get(name).with_context(|| match all.is_empty() {
        true => format!("There is no file '{name}'"),
        false => format!("There is no file '{name}' and nothing was imported under this name. Known: {}", known()),
    })?;
    let file = dir.join(&r.file);
    ensure!(
        file.exists(),
        "'{name}' came from {}, which is not there any more. Name its new place: skald import FILE --name {name}",
        r.file
    );
    let first = ["import".to_string(), file.to_string_lossy().into_owned(), format!("--name={name}")];
    let (new, key) = (o.args(dir), |a: &String| a.split('=').next().unwrap_or_default().to_string());
    let gone: &[&str] = if o.beast { &["--human", "--bones", "--static"] } else { &[] };
    let gone: &[&str] = if o.human { &["--beast", "--static"] } else { gone };
    let old = r.args.iter().filter(|a| !new.iter().any(|n| key(n) == key(a)) && !gone.contains(&&*key(a)));
    let mut all = Line::try_parse_from(first.into_iter().chain(old.chain(&new).cloned()))
        .with_context(|| format!("{FILE}: the arguments of '{name}' are not valid"))?
        .o;
    all.bones = all.bones.map(|b| dir.join(b));
    if o.motions {
        (all.motions, all.no_motions) = (true, false);
    }
    all.replace = o.replace;
    Ok(all)
}
impl Opts {
    pub fn args(&self, dir: &Path) -> Vec<String> {
        let values = [
            ("scale", self.scale.map(|s| s.to_string())),
            ("up", self.up.clone()),
            ("turn", self.turn.map(|t| t.to_string())),
            ("scene", self.scene.clone()),
            ("file-scene", self.file_scene.clone()),
            ("library", self.library.clone()),
            ("bones", self.bones.as_ref().map(|b| way(dir, b))),
            ("range", self.range.map(|[a, b]| format!("{a},{b}"))),
            ("credit", self.credit.clone()),
        ];
        let flags = [
            ("static", self.rigid),
            ("masks", self.masks),
            ("split", self.split),
            ("calm", self.calm),
            ("beast", self.beast),
            ("human", self.human),
            ("no-motions", self.no_motions),
            ("loop", self.round),
        ];
        let values = values.into_iter().filter_map(|(k, v)| Some(format!("--{k}={}", v?)));
        values.chain(flags.into_iter().filter(|f| f.1).map(|(k, _)| format!("--{k}"))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::tests::opts;
    #[test]
    fn files_are_named_from_the_game() {
        let at = std::env::temp_dir().join("skald_way");
        assert_eq!(way(&at.join("games/a"), &at.join("models/my chair.fbx")), "../../models/my chair.fbx");
        assert_eq!(way(&at, &at.join("chair.glb")), "chair.glb");
    }
    #[test]
    fn another_file_is_told_from_the_same_one() {
        let at = std::env::temp_dir().join(format!("skald_from_{}", std::process::id()));
        std::fs::create_dir_all(at.join("a")).unwrap();
        std::fs::write(at.join("a/chair.fbx"), "").unwrap();
        let mut r = Record { file: "a/chair.fbx".into(), ..Default::default() };
        let is = |r: &Record, f: &str| r.is_from(&at, &at.join(f));
        assert!(is(&r, "a/chair.fbx") && is(&r, "a/chair.glb") && !is(&r, "b/chair.fbx") && !is(&r, "a/sofa.fbx"));
        r.file = "gone/chair.fbx".into();
        assert!(is(&r, "b/chair.fbx"), "it moved");
        (r.file, r.place) = ("chair.glb".into(), "0123abcd".into());
        assert!(is(&r, "chair.glb") && !is(&r, "sofa.glb") && r.whence() == "chair.glb in another folder");
        std::fs::remove_dir_all(at).unwrap();
    }
    #[test]
    fn the_same_order_comes_back() {
        let at = std::env::temp_dir().join(format!("skald_again_{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("a.fbx"), "").unwrap();
        let o = Opts {
            scale: Some(0.01),
            up: Some("z".into()),
            file_scene: Some("roof".into()),
            turn: Some(-90.0),
            calm: true,
            credit: Some("me, CC0".into()),
            ..opts()
        };
        let r = Record { file: "a.fbx".into(), args: o.args(&at), ..Default::default() };
        save(&at, &All::from([("chair".to_string(), r)])).unwrap();
        let of = |n: &str| again(&at, &Opts { file: n.into(), ..opts() });
        let back = of("chair").unwrap().unwrap();
        assert_eq!((back.scale, back.turn, back.calm, back.split), (Some(0.01), Some(-90.0), true, false));
        assert_eq!((back.name.as_deref(), back.credit.as_deref()), (Some("chair"), Some("me, CC0")));
        assert_eq!((back.up.as_deref(), back.file_scene.as_deref()), (Some("z"), Some("roof")));
        assert!(back.file.ends_with("a.fbx") && of("chair.glb").unwrap().is_none());
        let more = Opts { file: "chair".into(), scale: Some(2.0), split: true, ..opts() };
        let back = again(&at, &more).unwrap().unwrap();
        assert_eq!((back.scale, back.turn, back.calm, back.split), (Some(2.0), Some(-90.0), true, true));
        let all = All::from([(
            "dog".to_string(),
            Record {
                file: "a.fbx".into(),
                args: vec!["--human".into(), "--bones=b.toml".into()],
                ..Default::default()
            },
        )]);
        save(&at, &all).unwrap();
        let back = again(&at, &Opts { file: "dog".into(), beast: true, ..opts() }).unwrap().unwrap();
        assert!(back.beast && !back.human && back.bones.is_none());
        assert!(of("table").map(|_| ()).unwrap_err().to_string().contains("Known: dog"));
        std::fs::remove_dir_all(at).unwrap();
    }
}

use super::super::{
    on,
    shop::Shop,
    source::{Got, Source},
};
use anyhow::{Context, Result, bail};
use skald_core::files::{self, Workspace};
use skald_edit::{Project, Value, actions::Args, json};
use skald_packages::{
    Index, Lock, Locked, Package,
    contents::Contents,
    index::Archive,
    source::{At, Origin},
    sum::{Sha256, Sum},
};
use std::{cell::RefCell, collections::BTreeMap, env, fs, path::PathBuf, process, rc::Rc};

pub const GIT: &str = "https://github.com/mira/fog";
const COMMIT: &str = "4be1c07f4be1c07f4be1c07f4be1c07f4be1c07f";

pub struct Bench {
    pub dir: PathBuf,
    lists: BTreeMap<String, BTreeMap<String, Vec<Value>>>,
    pub loads: Rc<RefCell<Vec<String>>>,
}
struct Shelf {
    dir: PathBuf,
    lists: BTreeMap<String, Index>,
    loads: Rc<RefCell<Vec<String>>>,
}

impl Bench {
    pub fn new(name: &str) -> Self {
        let dir = env::temp_dir().join(format!("skald-package-{name}-{}", process::id()));
        fs::remove_dir_all(&dir).ok();
        let b = Self { dir, lists: BTreeMap::from([("skald".into(), BTreeMap::new())]), loads: Rc::default() };
        b.put("work/skald.toml", "");
        b.game("title = \"G\"\nstart = \"start\"\n");
        b
    }
    pub fn with_lamps(name: &str) -> Self {
        let mut b = Self::new(name);
        b.publish("skald", "lamps 1.0.0", &[]);
        b
    }
    pub fn put(&self, path: &str, text: &str) {
        let path = self.dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    pub fn game(&self, text: &str) {
        self.put("work/games/g/game.toml", text);
    }
    pub fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.dir.join(path)).ok()
    }
    pub fn both(&self) -> (Option<String>, Option<String>) {
        (self.read("work/games/g/game.toml"), self.read("work/games/g/packages.lock"))
    }
    pub fn lock(&self) -> Vec<String> {
        let lock = Lock::parse(&self.both().1.unwrap_or("format = 1".into())).unwrap();
        lock.package.iter().map(|l| format!("{} {} {}", l.name, l.version, l.from)).collect()
    }
    pub fn folder(&self, at: &str, line: &str, more: &[(&str, &str)]) {
        let words: Vec<&str> = line.split(' ').collect();
        let name = words[0];
        let mut text = format!("format = 2\nname = \"{name}\"\nversion = \"{}\"\nabout = \"Has {name}\"\n", words[1]);
        text += "licence = \"MIT\"\n";
        if more.iter().any(|(path, _)| *path == "uses") {
            text += "uses = [\"network\"]\n";
        }
        text += "[needs]\n";
        for (need, wish) in words[2..].iter().map(|w| w.split_once('@').unwrap()) {
            text += &format!("{need} = \"{wish}\"\n");
        }
        self.put(&format!("{at}/package.toml"), &text);
        self.put(&format!("{at}/README.md"), name);
        self.put(&format!("{at}/parts/{name}_part.luau"), "return {}");
        for (path, text) in more.iter().filter(|(path, _)| *path != "uses") {
            self.put(&format!("{at}/{path}"), text);
        }
    }
    pub fn publish(&mut self, list: &str, line: &str, more: &[(&str, &str)]) {
        let (name, version) = (line.split(' ').next().unwrap(), line.split(' ').nth(1).unwrap());
        let at = format!("shelf/{list}/{name}-{version}");
        self.folder(&at, line, more);
        let dir = self.dir.join(&at);
        let (info, all) = (Package::open(&dir, name).unwrap().info, Contents::read(&dir).unwrap());
        let entry = json!({
            "version": version,
            "sum": Sum::of_folder(&dir).unwrap(),
            "archive": {"url": "https://a.b/c.zip", "size": 400_000, "sha256": Sha256::of(b"")},
            "official": list == "skald" && name != "lamps",
            "needs": info.needs,
            "brings": all.brings,
            "uses": all.uses,
        });
        self.lists.entry(list.into()).or_default().entry(name.into()).or_default().push(entry);
    }
    pub fn mark(&mut self, name: &str, key: &str, why: &str) {
        for entry in self.lists.get_mut("skald").unwrap().get_mut(name).unwrap() {
            entry[key] = json!(why);
        }
    }
    fn indexes(&self) -> BTreeMap<String, Index> {
        let listed = |(name, versions): (&String, &Vec<Value>)| {
            json!({
                "name": name, "owner": if name == "lamps" { "mira" } else { "Skald" }, "title": "", "licence": "MIT",
                "about": format!("Has {name}"), "tags": ["tested"], "versions": versions,
            })
        };
        let index = |all: &BTreeMap<String, Vec<Value>>| {
            let packages: Vec<Value> = all.iter().map(listed).collect();
            Index::parse(&json!({"format": 1, "packages": packages}).to_string()).unwrap()
        };
        self.lists.iter().map(|(list, all)| (list.clone(), index(all))).collect()
    }
    pub fn shop(&self) -> Shop {
        let work = self.dir.join("work");
        let root = Workspace::shared(&work, &work);
        Shop {
            game: Ok(Project::new(root.game("g"))),
            root,
            at: work.join("games/g"),
            store: self.dir.join("store"),
            source: Box::new(Shelf { dir: self.dir.clone(), lists: self.indexes(), loads: self.loads.clone() }),
            recent: vec![],
            say: |_| {},
            shown: false,
        }
    }
    pub fn run(&self, name: &str, args: Value) -> Value {
        self.tried(name, args).unwrap_or_else(|e| panic!("{name}: {e:#}"))
    }
    pub fn tried(&self, name: &str, args: Value) -> Result<Value> {
        on(&mut self.shop(), name, &Args::from(args))
    }
    pub fn says(&self, name: &str, args: Value) -> String {
        let before = self.both();
        let said = format!("{:#}", self.tried(name, args).unwrap_err());
        assert_eq!(self.both(), before, "{said}");
        said
    }
    pub fn there_and_back(&self, name: &str, args: Value) -> Value {
        let before = self.both();
        let mut dry = args.clone();
        dry["dry"] = json!(true);
        let loaded = self.loads.borrow().len();
        let planned = self.run(name, dry);
        assert_eq!(
            (self.both(), self.loads.borrow().len()),
            (before.clone(), loaded),
            "{name} --dry changed something"
        );
        let mut shop = self.shop();
        let value = on(&mut shop, name, &Args::from(args)).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        assert_eq!((&planned["changed"], &planned["dry"]), (&value["changed"], &json!(true)), "{name}");
        let after = self.both();
        assert_ne!(after, before, "{name}");
        let project = shop.project().unwrap();
        assert_eq!(project.undo().as_deref(), value["undo"].as_str(), "{name}");
        shop.save().unwrap();
        assert_eq!(self.both(), before, "undoing {name} left something");
        assert!(shop.project().unwrap().redo().is_some());
        shop.save().unwrap();
        assert_eq!(self.both(), after, "{name} again");
        value
    }
}
impl Drop for Bench {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.dir).ok();
    }
}
impl Shelf {
    fn keep(&self, from: &str, locked: &Locked) -> Result<PathBuf> {
        let to = self.dir.join("store").join(locked.folder().context("no folder")?);
        if to.exists() {
            return Ok(to);
        }
        let from = self.dir.join("shelf").join(from);
        for file in files::walk(&from) {
            let at = to.join(file.strip_prefix(&from)?);
            fs::create_dir_all(at.parent().context("no folder")?)?;
            fs::copy(file, at)?;
        }
        self.loads.borrow_mut().push(format!("{} {}", locked.name, locked.version));
        Ok(to)
    }
}
impl Source for Shelf {
    fn names(&self) -> Vec<String> {
        self.lists.keys().cloned().collect()
    }
    fn list(&self, name: &str) -> Result<Got> {
        let index = self.lists.get(name).with_context(|| format!("there is no list '{name}'"))?.clone();
        Ok(Got { index, warnings: vec![] })
    }
    fn picture(&self, _: &str, url: &str) -> Result<PathBuf> {
        bail!("{url} has no picture")
    }
    fn from_list(&self, list: &str, locked: &Locked, _: &Archive) -> Result<PathBuf> {
        self.keep(&format!("{list}/{}-{}", locked.name, locked.version), locked)
    }
    fn from_git(&self, name: &str, address: &str, at: &At) -> Result<(PathBuf, Locked)> {
        let dir = self.dir.join("shelf/git").join(name);
        let locked = Locked {
            name: name.into(),
            version: Package::open(&dir, name)?.info.version,
            from: Origin::Git(address.into()),
            tag: at.tag().map(String::from),
            commit: Some(COMMIT.to_string().try_into().unwrap()),
            sum: Some(Sum::of_folder(&dir)?),
        };
        Ok((self.keep(&format!("git/{name}"), &locked)?, locked))
    }
    fn from_lock(&self, locked: &Locked) -> Result<PathBuf> {
        self.keep(&format!("git/{}", locked.name), locked)
    }
}

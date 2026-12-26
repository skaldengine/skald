use super::example::{Taken, Wanted, take};
use crate::tools::{
    TestOpts, check,
    package::{
        self,
        source::{Got, Source},
    },
    test,
};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_packages::{
    Index, Locked,
    index::Archive,
    source::At,
    sum::{Sha256, Sum},
};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
};

const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

struct Net {
    index: Index,
    dir: PathBuf,
    loaded: RefCell<Vec<String>>,
}
impl Source for Net {
    fn names(&self) -> Vec<String> {
        vec![]
    }
    fn list(&self, name: &str) -> Result<Got> {
        ensure!(name == skald_fetch::LIST_OF_EXAMPLES, "'{name}' has no examples");
        Ok(Got { index: self.index.clone(), warnings: vec![] })
    }
    fn picture(&self, _: &str, url: &str) -> Result<PathBuf> {
        ensure!(!url.contains("later"), "no picture");
        Ok(url.rsplit('/').next().unwrap().into())
    }
    fn from_list(&self, list: &str, locked: &Locked, _: &Archive) -> Result<PathBuf> {
        assert_eq!(locked.from.to_string(), list);
        assert_eq!(locked.sum, Sum::of_folder(&self.dir).ok());
        self.loaded.borrow_mut().push(format!("{} {}", locked.name, locked.version));
        Ok(self.dir.clone())
    }
    fn from_git(&self, _: &str, _: &str, _: &At) -> Result<(PathBuf, Locked)> {
        bail!("no example comes from Git")
    }
    fn from_lock(&self, _: &Locked) -> Result<PathBuf> {
        bail!("no example comes from a lock")
    }
}
fn listed(name: &str, needs: &str, sum: &Sum, more: &[(&str, &str)]) -> Value {
    let mut version = json!({
        "version": "0.1.0", "sum": sum, "official": true, "needs": {"skald": needs},
        "archive": {"url": "https://a.b/c.zip", "size": 9, "sha256": Sha256::of(b"")},
    });
    more.iter().for_each(|(key, why)| version[*key] = json!(why));
    json!({
        "name": name, "owner": "skaldengine", "kind": "example", "title": name.to_uppercase(), "about": "a cube",
        "picture": format!("https://a.b/{name}.jpg"), "versions": [version],
    })
}
fn garden(base: &Path) -> Net {
    let dir = base.join("examples/garden");
    skald_start::create(&dir, "garden", skald_start::kind("empty").unwrap()).unwrap();
    let info = "format = 2\nname = \"garden\"\nversion = \"0.1.0\"\nkind = \"example\"\ntitle = \"Garden\"\n\
                about = \"a cube in a garden\"\nlicence = \"MIT\"\n[needs]\nskald = \"0.0.1\"\n";
    fs::write(dir.join("package.toml"), info).unwrap();
    let sum = Sum::of_folder(&dir).unwrap();
    let have = env!("CARGO_PKG_VERSION").split('-').next().unwrap();
    let all = [
        listed("garden", have, &sum, &[]),
        listed("older", "0.0.1", &sum, &[]),
        listed("later", "99", &sum, &[]),
        listed("broken", have, &sum, &[("withdrawn", "it cannot be won")]),
    ];
    let index = Index::parse(&json!({"format": 1, "packages": all}).to_string()).unwrap();
    Net { index, dir, loaded: RefCell::default() }
}
fn base(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("skald-example-{name}-{}", std::process::id()));
    fs::remove_dir_all(&base).ok();
    fs::create_dir_all(&base).unwrap();
    base
}

#[test]
fn a_game_that_began_with_an_example_is_won_by_its_bot() {
    let base = base("won");
    let (net, home) = (garden(&base), Path::new(HOME));
    let on = |name, what, untested| take(&net, &base, name, &Wanted { what, untested }, &|_| {});
    let Taken { new, about, scene } = on(None, "garden", false).unwrap();
    assert_eq!((&new.dir, about.as_str(), scene.as_str()), (&base.join("garden"), "a cube in a garden", "start"));
    assert_eq!(*net.loaded.borrow(), ["garden 0.1.0"]);

    let near = on(Some("near"), "./examples/garden", false).unwrap().new.dir;
    assert_eq!((net.loaded.borrow().len(), near.join("package.toml").exists()), (1, false));
    let (root, game) = Workspace::of(home, &near);
    assert_eq!(check(&root, &game, true).unwrap(), Vec::<String>::new());
    let bots = test(&root, &game, TestOpts { jobs: Some(1), ..Default::default() }, |_| {}).unwrap();
    assert!(!bots.is_empty() && bots.iter().all(|b| b.ok));
    fs::remove_dir_all(base).ok();
}
#[test]
fn an_example_that_cannot_come_says_why() {
    let base = base("why");
    let net = garden(&base);
    let on = |name, what, untested| take(&net, &base, name, &Wanted { what, untested }, &|_| {});
    let why = |what, untested| format!("{:#}", on(Some("mine"), what, untested).err().unwrap());
    assert!(why("gardn", false).contains("did you mean 'garden'?"));
    assert!(why("chess", false).contains("There are: garden, older, later, broken"));
    assert!(why("My Game", false).contains("skald new --list"));
    assert!(why("later", true).contains("needs Skald 99"));
    assert!(why("broken", true).contains("it cannot be won"));
    assert!(why("older", false).ends_with("add --untested"));
    assert!(why("../nowhere", false).contains("there is no example in"));
    assert!(net.loaded.borrow().is_empty() && !base.join("mine").exists());
    on(Some("mine"), "older", true).unwrap();
    assert_eq!(*net.loaded.borrow(), ["older 0.1.0"]);
    fs::remove_dir_all(base).ok();
}
#[test]
fn the_examples_are_listed_with_pictures_and_reasons() {
    let base = base("listed");
    let net = garden(&base);
    let (all, warnings) = package::examples(&net, true).unwrap();
    let shown: Vec<_> = all.iter().map(|e| (e.name.as_str(), e.picture.is_some(), e.why_not.is_some())).collect();
    assert_eq!(shown, [("garden", true, false), ("older", true, true), ("later", false, true), ("broken", true, true)]);
    assert!(warnings.is_empty() && package::examples(&net, false).unwrap().0[0].picture.is_none());
    let told = super::example::listed(Ok(net));
    assert_eq!((&told["examples"][0]["title"], &told["warnings"]), (&json!("GARDEN"), &json!([])));
    let told = super::example::listed(Err::<Net, _>(anyhow::anyhow!("no connection")));
    assert!(told["warnings"][0].as_str().unwrap().ends_with("no connection"));
    fs::remove_dir_all(base).ok();
}

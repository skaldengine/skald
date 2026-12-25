mod conflicts;
mod large;
mod lists;
mod places;
mod standing;

use super::*;
use crate::{
    index::Index,
    sum::{Sha256, Sum},
};
use serde_json::{Map, Value, json};

const GIT: &str = "https://github.com/mira/lanterns";

#[derive(Clone)]
pub struct Case {
    game: BTreeMap<String, Asked>,
    lock: Lock,
    lists: BTreeMap<String, Index>,
    found: BTreeMap<String, Found>,
    skald: Version,
    update: Update,
    untested: bool,
    allow: Vec<Allowed>,
}

pub fn version(text: &str) -> Version {
    Version::of(text).unwrap()
}
fn sum(list: &str, name: &str, version: &str) -> Sum {
    Sum::of(&Sha256::of(format!("{list} {name} {version}").as_bytes()))
}
fn commit() -> Commit {
    "4be1c07f".repeat(5).try_into().unwrap()
}
fn needs(words: &[&str]) -> Map<String, Value> {
    words.iter().map(|w| w.split_once('@').unwrap()).map(|(n, w)| (n.to_string(), json!(w))).collect()
}
fn index(list: &str, lines: &str) -> Index {
    let mut packages: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for line in lines.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut parts = line.split("; ");
        let words: Vec<_> = parts.next().unwrap().split_whitespace().collect();
        let (name, number) = (words[0], words[1]);
        let mut entry = json!({
            "version": number,
            "sum": sum(list, name, number),
            "archive": {"url": "https://a.b/c.zip", "size": 1, "sha256": Sha256::of(b"")},
            "needs": needs(&words[2..]),
        });
        for part in parts {
            let (key, value) = part.split_once(' ').unwrap();
            entry[key] = match key {
                "works" | "native" => json!(value.split(' ').collect::<Vec<_>>()),
                "withdrawn" | "blocked" => json!(value),
                _ => panic!("{key}"),
            };
        }
        packages.entry(name).or_default().push(entry);
    }
    let kind = |name: &str| if name == "kart_race" { "example" } else { "package" };
    let packages: Vec<_> = packages
        .into_iter()
        .map(|(name, versions)| json!({"name": name, "owner": "a", "kind": kind(name), "versions": versions}))
        .collect();
    Index::parse(&json!({"format": 1, "packages": packages}).to_string()).unwrap()
}
pub fn case(game: &str, list: &str) -> Case {
    Case {
        game: toml::from_str(game).unwrap(),
        lock: Lock::default(),
        lists: BTreeMap::from([("skald".into(), index("skald", list))]),
        found: BTreeMap::new(),
        skald: version("0.3.2"),
        update: Update::Nothing,
        untested: false,
        allow: vec![],
    }
}
impl Case {
    pub fn list(mut self, name: &str, lines: &str) -> Self {
        self.lists.insert(name.into(), index(name, lines));
        self
    }
    pub fn locked(mut self, lines: &str) -> Self {
        for line in lines.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let words: Vec<_> = line.split(' ').collect();
            let from = words.get(2).copied().unwrap_or("skald");
            self.lock.package.push(Locked {
                name: words[0].into(),
                version: version(words[1]),
                from: match from {
                    "git" => Origin::Git(GIT.into()),
                    _ => from.to_string().try_into().unwrap(),
                },
                tag: None,
                commit: (from == "git").then(commit),
                sum: (from != "folder").then(|| sum(from, words[0], words[1])),
            });
        }
        self
    }
    fn there(mut self, line: &str, git: Option<Checkout>) -> Self {
        let words: Vec<_> = line.split(' ').collect();
        let mut text = format!("format = 2\nname = '{}'\nversion = '{}'\n[needs]\n", words[0], words[1]);
        for (name, wish) in words[2..].iter().map(|w| w.split_once('@').unwrap()) {
            text += &format!("{name} = '{wish}'\n");
        }
        let manifest = Manifest::parse(&text).unwrap();
        self.found.insert(words[0].into(), Found { manifest, git });
        self
    }
    pub fn folder(self, line: &str) -> Self {
        self.there(line, None)
    }
    pub fn git(self, line: &str) -> Self {
        let words: Vec<_> = line.split(' ').collect();
        let sum = sum("git", words[0], words[1]);
        self.there(line, Some(Checkout { address: GIT.into(), commit: commit(), sum }))
    }
    pub fn skald(mut self, text: &str) -> Self {
        self.skald = version(text);
        self
    }
    pub fn update(mut self, names: &str) -> Self {
        self.update = match names {
            "all" => Update::All,
            _ => Update::Only(names.split(' ').map(String::from).collect()),
        };
        self
    }
    pub fn untested(mut self) -> Self {
        self.untested = true;
        self
    }
    pub fn allow(mut self, text: &str) -> Self {
        self.allow.push(text.to_string().try_into().unwrap());
        self
    }
    pub fn choose(&self) -> Result<Choice> {
        choose(&Question {
            packages: &self.game,
            lock: &self.lock,
            lists: &self.lists,
            found: &self.found,
            skald: self.skald,
            native: &["cars"],
            update: &self.update,
            untested: self.untested,
            allow_blocked: &self.allow,
        })
    }
    fn turned(&self) -> Self {
        let mut other = self.clone();
        other.lock.package.reverse();
        for list in other.lists.values_mut() {
            list.packages.reverse();
            list.packages.iter_mut().for_each(|p| p.versions.reverse());
        }
        other
    }
    pub fn gets(&self, wanted: &str) -> Choice {
        let choice = self.choose().unwrap();
        let line = |p: &Locked| match &p.from {
            Origin::Skald => format!("{} {}", p.name, p.version),
            from => format!("{} {} {from}", p.name, p.version),
        };
        let have: Vec<_> = choice.lock.package.iter().map(line).collect();
        let wanted: Vec<_> = wanted.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        assert_eq!(have, wanted);
        assert_eq!(self.turned().choose().unwrap(), choice);
        let text = choice.lock.text().unwrap();
        let again =
            Self { lock: Lock::parse(&text).unwrap(), update: Update::Nothing, untested: false, ..self.clone() };
        assert_eq!(again.choose().unwrap().lock.text().unwrap(), text);
        choice
    }
    pub fn says(&self, wanted: &str) {
        let text = self.choose().map(|c| c.lock).unwrap_err().to_string();
        assert_eq!(text, wanted);
        assert_eq!(self.turned().choose().unwrap_err().to_string(), text);
    }
}
impl Choice {
    pub fn of(&self, name: &str) -> &Picked {
        self.picked.iter().find(|p| p.name == name).unwrap()
    }
    pub fn newer(&self, name: &str) -> &str {
        self.of(name).newer.as_deref().unwrap_or_default()
    }
}

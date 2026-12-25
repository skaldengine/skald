use super::shop::{Shop, State, Wants};
use anyhow::{Context, Result};
use skald_packages::{
    Index, Lock, Locked, Package, Places, Wish, all_in,
    choose::{Checkout, Choice, Found, Question, SKALD, Update, choose},
    index::{Listed, Published},
    manifest::{NATIVE, skald},
    source::{Asked, At, Origin},
    valid_name,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Stock {
    pub lists: BTreeMap<String, Index>,
    pub found: BTreeMap<String, Found>,
    pub warnings: Vec<String>,
}
#[derive(Clone, Copy)]
pub struct Goal<'a> {
    pub packages: &'a Wants,
    pub state: &'a State,
    pub update: &'a Update,
    pub untested: bool,
}
type Open = Vec<(String, String)>;

impl Stock {
    pub fn gather(shop: &Shop, goal: Goal) -> Result<Self> {
        let places = shop.places()?;
        let mut stock = Self::default();
        for p in places.homes().iter().flat_map(|home| all_in(home)).flatten() {
            stock.found.entry(p.info.name.clone()).or_insert(Found { manifest: p.info, git: None });
        }
        let mut open: Open = goal.packages.keys().map(|n| (n.clone(), SKALD.into())).collect();
        let mut seen = BTreeSet::new();
        while let Some((name, list)) = open.pop() {
            if seen.insert(name.clone()) && valid_name(&name) {
                open.extend(stock.look(shop, &places, goal, &name, list)?);
            }
        }
        Ok(stock)
    }
    fn look(&mut self, shop: &Shop, places: &Places, goal: Goal, name: &str, list: String) -> Result<Open> {
        if !self.found.contains_key(name) {
            if let Some(dir) = places.own(name) {
                Package::read(&dir)?;
            }
            match goal.packages.get(name) {
                Some(Asked::Folder(path)) => {
                    let manifest = places.named(name, path)?.info;
                    self.found.insert(name.into(), Found { manifest, git: None });
                }
                Some(Asked::Git { address, at }) => self.git(shop, places, goal, name, (address, at))?,
                Some(Asked::Listed { from: Some(list), .. }) => return self.listed(shop, name, list),
                Some(Asked::Listed { from: None, .. }) => return self.listed(shop, name, SKALD),
                None => return self.listed(shop, name, &list),
            }
        }
        let needs = self.found[name].manifest.needs.keys().filter(|n| n.as_str() != SKALD);
        Ok(needs.map(|n| (n.clone(), SKALD.into())).collect())
    }
    fn listed(&mut self, shop: &Shop, name: &str, list: &str) -> Result<Open> {
        let Some(listed) = self.fill(shop, list)?.get(name) else { return Ok(vec![]) };
        let needs: BTreeSet<&String> = listed.versions.iter().flat_map(|v| v.needs.keys()).collect();
        Ok(needs.into_iter().filter(|n| n.as_str() != SKALD).map(|n| (n.clone(), list.into())).collect())
    }
    pub fn fill(&mut self, shop: &Shop, list: &str) -> Result<&Index> {
        if !self.lists.contains_key(list) {
            let got = shop.source.list(list)?;
            self.warnings.extend(got.warnings);
            self.lists.insert(list.into(), got.index);
        }
        Ok(&self.lists[list])
    }
    fn git(&mut self, shop: &Shop, places: &Places, goal: Goal, name: &str, (address, at): (&str, &At)) -> Result<()> {
        let suits = |l: &&Locked| goal.packages.get(name).is_some_and(|asked| l.answers(asked));
        let known = goal.state.lock.get(name).filter(|l| !goal.update.raises(name) && suits(l));
        let (dir, locked) = match known {
            Some(locked) => {
                let dir = places.kept(locked).map_or_else(|| shop.source.from_lock(locked), Ok)?;
                (dir, locked.clone())
            }
            None => {
                (shop.say)(&format!("Loading {name} from {address} …"));
                shop.source.from_git(name, address, at)?
            }
        };
        let manifest = Package::open(&dir, name)?.info;
        let (commit, sum) = locked.commit.zip(locked.sum).context("a package from Git has no commit")?;
        let git = Some(Checkout { address: address.into(), commit, sum });
        self.found.insert(name.into(), Found { manifest, git });
        Ok(())
    }
    pub fn choose(&self, goal: Goal) -> Result<Choice> {
        choose(&Question {
            packages: goal.packages,
            lock: &goal.state.lock,
            lists: &self.lists,
            found: &self.found,
            skald: skald(),
            native: NATIVE,
            update: goal.update,
            untested: goal.untested,
            allow_blocked: &goal.state.allow_blocked,
        })
    }
    pub fn published(&self, locked: &Locked) -> Option<(&Listed, &Published)> {
        let listed = self.lists.get(list_of(&locked.from)?)?.get(&locked.name)?;
        Some((listed, listed.versions.iter().find(|v| v.version == locked.version)?))
    }
    pub fn load(&self, shop: &Shop, places: &Places, lock: &Lock) -> Result<()> {
        for l in lock.package.iter().filter(|l| l.from != Origin::Folder) {
            if places.kept(l).is_none() {
                (shop.say)(&format!("Loading {} {} …", l.name, l.version));
            }
            let Some(list) = list_of(&l.from) else {
                shop.source.from_lock(l)?;
                continue;
            };
            let missing = || format!("the list '{list}' does not have {} {} any more", l.name, l.version);
            let (_, published) = self.published(l).with_context(missing)?;
            shop.source.from_list(list, l, &published.archive)?;
        }
        Ok(())
    }
    pub fn because(&self, lock: &Lock, name: &str) -> Option<String> {
        let needs = |l: &&Locked| l.name != name && self.needs(l).is_some_and(|n| n.contains_key(name));
        lock.package.iter().find(needs).map(|l| l.name.clone())
    }
    fn needs(&self, locked: &Locked) -> Option<&BTreeMap<String, Wish>> {
        let listed = self.published(locked).map(|p| &p.1.needs);
        listed.or_else(|| self.found.get(&locked.name).map(|f| &f.manifest.needs))
    }
}
pub fn list_of(from: &Origin) -> Option<&str> {
    match from {
        Origin::Skald => Some(SKALD),
        Origin::Registry(name) => Some(name),
        Origin::Git(_) | Origin::Folder => None,
    }
}
pub fn place(list: &str) -> String {
    if list == SKALD { "the list of Skald".into() } else { format!("the list '{list}'") }
}

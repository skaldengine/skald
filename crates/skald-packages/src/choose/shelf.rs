use super::{
    search::{Halt, Need},
    *,
};
use crate::{ENGINE, index::Listed, manifest::Kind};

#[derive(Clone, Copy)]
pub struct Candidate<'a> {
    pub version: Version,
    pub needs: &'a BTreeMap<String, Wish>,
    pub sum: Option<&'a Sum>,
    pub commit: Option<&'a Commit>,
    pub withdrawn: Option<&'a str>,
    pub blocked: Option<&'a str>,
    pub standing: Standing<'a>,
    pub locked: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Standing<'a> {
    Fits,
    Untested(&'a Wish),
    TooNew(&'a Wish),
    Lacks(&'a str),
}
type Wants<'a> = (&'a BTreeMap<String, Wish>, &'a [String], &'a [Wish]);

impl<'a> Standing<'a> {
    pub fn of((needs, native, works): Wants<'a>, engine: Version, skald: Version, there: &[&str]) -> Self {
        if let Some(part) = native.iter().find(|n| !there.contains(&n.as_str())) {
            return Self::Lacks(part);
        }
        match needs.get(SKALD) {
            Some(w) if w.takes(engine) || works.iter().any(|w| w.takes(skald)) => Self::Fits,
            Some(w) if w.floor() > engine => Self::TooNew(w),
            Some(w) => Self::Untested(w),
            None => Self::Fits,
        }
    }
    pub fn problem(self, skald: Version) -> Option<String> {
        match self {
            Self::Fits => None,
            Self::TooNew(w) => Some(format!("needs Skald {w}")),
            Self::Lacks(part) => {
                Some(format!("switches on '{}', which Skald {skald} does not have", words::plain(part)))
            }
            Self::Untested(_) => Some(format!("nobody has tried it with Skald {skald} yet")),
        }
    }
}
pub struct Shelf<'a> {
    pub question: &'a Question<'a>,
    lists: BTreeMap<&'a str, BTreeMap<&'a str, &'a Listed>>,
}

impl<'a> Shelf<'a> {
    pub fn new(question: &'a Question<'a>) -> Self {
        let names = |index: &'a Index| index.packages.iter().map(|p| (p.name.as_str(), p)).collect();
        Self { question, lists: question.lists.iter().map(|(name, index)| (name.as_str(), names(index))).collect() }
    }
    pub fn origin(&self, name: &str, by: Option<&Origin>) -> Origin {
        let q = self.question;
        if q.found.get(name).is_some_and(|f| f.git.is_none()) {
            return Origin::Folder;
        }
        match (q.packages.get(name), by) {
            (Some(Asked::Listed { from: Some(list), .. }), _) => Origin::Registry(list.clone()),
            (Some(Asked::Listed { from: None, .. }), _) => Origin::Skald,
            (Some(Asked::Git { address, .. }), _) => Origin::Git(address.clone()),
            (Some(Asked::Folder(_)), _) => Origin::Folder,
            (None, Some(Origin::Registry(list))) => Origin::Registry(list.clone()),
            (None, _) => Origin::Skald,
        }
    }
    pub fn listed(&self, name: &str, origin: &Origin) -> Option<&'a Listed> {
        self.lists.get(list(origin)?)?.get(name).copied()
    }
    pub fn locked(&self, name: &str, origin: &Origin) -> Option<&'a Locked> {
        self.question.lock.get(name).filter(|l| l.from == *origin)
    }
    pub fn all(&self, name: &str, origin: &Origin, needs: &[Need<'a>]) -> Result<Vec<Candidate<'a>>, Halt<'a>> {
        let Some(list) = list(origin) else { return self.loose(name, origin) };
        if !self.lists.contains_key(list) {
            return Err(Halt::Stop(words::no_list(name, origin, needs)));
        }
        let Some(listed) = self.listed(name, origin) else {
            let elsewhere = *origin != Origin::Skald && self.listed(name, &Origin::Skald).is_some();
            return Err(Halt::dead(needs, words::missing(name, origin, needs, elsewhere)));
        };
        if listed.kind != Kind::Package {
            return Err(Halt::dead(needs, words::no_package(name, &listed.kind, needs)));
        }
        let locked = self.locked(name, origin);
        let mut all = vec![];
        for p in &listed.versions {
            let here = locked.filter(|l| l.version == p.version);
            if here.is_some_and(|l| l.sum.as_ref() != Some(&p.sum)) {
                return Err(Halt::Stop(words::changed(name, p.version, origin)));
            }
            all.push(Candidate {
                version: p.version,
                needs: &p.needs,
                sum: Some(&p.sum),
                commit: None,
                withdrawn: p.withdrawn.as_deref(),
                blocked: p.blocked.as_deref(),
                standing: self.standing(self.question.skald, (&p.needs, &p.native, &p.works)),
                locked: here.is_some(),
            });
        }
        all.sort_by_key(|c| std::cmp::Reverse(c.version));
        Ok(all)
    }
    fn loose(&self, name: &str, origin: &Origin) -> Result<Vec<Candidate<'a>>, Halt<'a>> {
        let git = |f: &&Found| match (&f.git, origin) {
            (Some(git), Origin::Git(address)) => git.address == *address,
            (None, Origin::Folder) => true,
            _ => false,
        };
        let Some(found) = self.question.found.get(name).filter(git) else {
            return Err(Halt::Stop(words::not_found(name, self.question.packages.get(name))));
        };
        let m = &found.manifest;
        let (sum, commit) = found.git.as_ref().map(|g| (&g.sum, &g.commit)).unzip();
        let here = self.locked(name, origin).filter(|l| l.version == m.version && l.commit.as_ref() == commit);
        if here.is_some_and(|l| l.sum.as_ref() != sum) {
            return Err(Halt::Stop(words::changed(name, m.version, origin)));
        }
        let engine = if m.format < 2 { ENGINE } else { self.question.skald };
        Ok(vec![Candidate {
            version: m.version,
            needs: &m.needs,
            sum,
            commit,
            withdrawn: None,
            blocked: None,
            standing: self.standing(engine, (&m.needs, &m.native, &[])),
            locked: here.is_some(),
        }])
    }
    fn standing(&self, engine: Version, wants: Wants<'a>) -> Standing<'a> {
        Standing::of(wants, engine, self.question.skald, self.question.native)
    }
    pub fn barred(&self, name: &str, c: &Candidate) -> bool {
        let allowed = |a: &Allowed| a.name == name && a.version == c.version;
        c.blocked.is_some() && !self.question.allow_blocked.iter().any(allowed)
    }
    pub fn usable(&self, name: &str, c: &Candidate) -> bool {
        !self.barred(name, c)
            && match c.standing {
                Standing::Fits => c.locked || c.withdrawn.is_none(),
                Standing::Untested(_) => c.locked || c.withdrawn.is_none() && self.question.untested,
                Standing::TooNew(_) | Standing::Lacks(_) => false,
            }
    }
    pub fn rank(&self, name: &str, c: &Candidate) -> u8 {
        let kept = c.locked && !self.question.update.raises(name);
        match (kept, c.withdrawn, c.standing) {
            (true, ..) => 0,
            (_, None, Standing::Fits) => 1,
            (_, None, _) if self.question.untested => 2,
            _ => 3,
        }
    }
}
fn list(origin: &Origin) -> Option<&str> {
    match origin {
        Origin::Skald => Some(SKALD),
        Origin::Registry(name) => Some(name),
        Origin::Git(_) | Origin::Folder => None,
    }
}

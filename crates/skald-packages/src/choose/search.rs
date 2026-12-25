use super::{
    shelf::{Candidate, Shelf},
    *,
};

const PATIENCE: usize = 1_000_000;

#[derive(Clone)]
pub struct Need<'a> {
    pub by: Option<&'a str>,
    pub wish: Option<&'a Wish>,
    pub from: Origin,
}
pub struct Taken<'a> {
    pub candidate: Candidate<'a>,
    pub from: Origin,
}
pub enum Halt<'a> {
    Dead { blame: BTreeSet<&'a str>, why: String, clear: bool },
    Stop(String),
}
struct Search<'a> {
    shelf: Shelf<'a>,
    needs: BTreeMap<&'a str, Vec<Need<'a>>>,
    taken: BTreeMap<&'a str, Taken<'a>>,
    steps: usize,
}

pub fn search<'a>(question: &'a Question<'a>) -> Result<BTreeMap<&'a str, Taken<'a>>> {
    let shelf = Shelf::new(question);
    let mut needs = BTreeMap::new();
    for (name, asked) in question.packages {
        let wish = match asked {
            Asked::Listed { version, .. } => Some(version),
            Asked::Git { .. } | Asked::Folder(_) => None,
        };
        needs.insert(name.as_str(), vec![Need { by: None, wish, from: shelf.origin(name, None) }]);
    }
    let mut search = Search { shelf, needs, taken: BTreeMap::new(), steps: 0 };
    match search.go() {
        Ok(()) => Ok(search.taken),
        Err(Halt::Dead { why, .. } | Halt::Stop(why)) => Err(anyhow::Error::msg(why)),
    }
}
impl<'a> Halt<'a> {
    pub fn dead(needs: &[Need<'a>], why: String) -> Self {
        Self::Dead { blame: needs.iter().filter_map(|n| n.by).collect(), why, clear: true }
    }
}
impl Need<'_> {
    pub fn takes(&self, version: Version) -> bool {
        self.wish.is_none_or(|w| w.takes(version))
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.wish.zip(other.wish).is_none_or(|(a, b)| a.overlaps(b))
    }
}
impl<'a> Search<'a> {
    fn walk(&mut self, steps: usize) -> Result<(), Halt<'a>> {
        self.steps += steps;
        if self.steps > PATIENCE { Err(Halt::Stop(words::given_up())) } else { Ok(()) }
    }
    fn next(&self) -> Option<&'a str> {
        let open = self.needs.keys().copied().filter(|name| !self.taken.contains_key(name));
        open.min_by_key(|name| {
            let q = self.shelf.question;
            let kept = q.lock.get(name).is_some() && !q.update.raises(name);
            (!kept, !q.packages.contains_key(*name), *name)
        })
    }
    fn go(&mut self) -> Result<(), Halt<'a>> {
        self.walk(self.needs.len())?;
        if self.needs.len() > MOST {
            return Err(Halt::Stop(words::too_many()));
        }
        let Some(name) = self.next() else { return Ok(()) };
        let needs = self.needs[name].clone();
        let from = needs[0].from.clone();
        let all = self.shelf.all(name, &from, &needs)?;
        self.walk(all.len() * needs.len())?;
        self.check_lock(name, &from, &needs, &all)?;
        let mut fitting: Vec<_> = all.iter().filter(|c| self.fits(name, &needs, c)).copied().collect();
        fitting.sort_by_key(|c| self.shelf.rank(name, c));
        if fitting.is_empty() {
            return Err(Halt::dead(&needs, words::nothing(&self.shelf, name, &needs, &all)));
        }
        let mut blame: BTreeSet<_> = needs.iter().filter_map(|n| n.by).collect();
        let mut said: Option<(String, bool)> = None;
        for candidate in fitting {
            self.walk(1 + candidate.needs.len())?;
            match self.attempt(name, candidate, &from) {
                Err(Halt::Dead { blame: more, why, clear }) if more.contains(name) => {
                    blame.extend(more.into_iter().filter(|n| *n != name));
                    if said.as_ref().is_none_or(|s| clear && !s.1) {
                        said = Some((why, clear));
                    }
                }
                end => return end,
            }
        }
        let (why, clear) = said.unwrap_or_default();
        Err(Halt::Dead { blame, why, clear })
    }
    fn fits(&self, name: &str, needs: &[Need], c: &Candidate) -> bool {
        needs.iter().all(|n| n.takes(c.version)) && self.shelf.usable(name, c)
    }
    fn check_lock(&self, name: &str, from: &Origin, needs: &[Need], all: &[Candidate]) -> Result<(), Halt<'a>> {
        let Some(locked) = self.shelf.locked(name, from) else { return Ok(()) };
        let wanted = needs.iter().all(|n| n.takes(locked.version));
        if !wanted || self.shelf.question.update.raises(name) || self.shelf.listed(name, from).is_none() {
            return Ok(());
        }
        match all.iter().find(|c| c.locked) {
            None => Err(Halt::Stop(words::gone(name, locked.version, from))),
            Some(c) if self.shelf.barred(name, c) => Err(Halt::Stop(words::barred(name, c))),
            Some(_) => Ok(()),
        }
    }
    fn attempt(&mut self, name: &'a str, candidate: Candidate<'a>, from: &Origin) -> Result<(), Halt<'a>> {
        self.taken.insert(name, Taken { candidate, from: from.clone() });
        let mut added = vec![];
        let mut end = Ok(());
        for (other, wish) in candidate.needs.iter().filter(|n| n.0 != SKALD) {
            let need = Need { by: Some(name), wish: Some(wish), from: self.shelf.origin(other, Some(from)) };
            end = self.clash(other, &need);
            if end.is_err() {
                break;
            }
            self.needs.entry(other).or_default().push(need);
            added.push(other.as_str());
        }
        let end = end.and_then(|()| self.go());
        if end.is_err() {
            for other in added {
                let left = self.needs.get_mut(other).map(|needs| {
                    needs.pop();
                    needs.len()
                });
                if left == Some(0) {
                    self.needs.remove(other);
                }
            }
            self.taken.remove(name);
        }
        end
    }
    fn clash(&mut self, name: &'a str, need: &Need<'a>) -> Result<(), Halt<'a>> {
        let there = self.needs.get(name).cloned().unwrap_or_default();
        self.walk(there.len())?;
        for other in &there {
            if other.from != need.from {
                return Err(Halt::dead(&[other.clone(), need.clone()], words::two_places(name, other, need)));
            }
            if !other.overlaps(need) {
                return Err(Halt::dead(&[other.clone(), need.clone()], words::clash(name, other, need)));
            }
        }
        let Some(taken) = self.taken.get(name) else { return Ok(()) };
        if need.takes(taken.candidate.version) {
            return Ok(());
        }
        let needs: Vec<_> = there.into_iter().chain([need.clone()]).collect();
        let all = self.shelf.all(name, &need.from, &needs)?;
        self.walk(all.len() * needs.len())?;
        let clear = !all.iter().any(|c| self.fits(name, &needs, c));
        let why = if clear { words::nothing(&self.shelf, name, &needs, &all) } else { words::apart(name, need) };
        Err(Halt::Dead { blame: need.by.into_iter().chain([name]).collect(), why, clear })
    }
}

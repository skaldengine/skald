use super::{
    search::{Need, Taken},
    shelf::{Candidate, Shelf, Standing},
    *,
};

type All<'a> = BTreeMap<&'a str, Taken<'a>>;

pub fn result<'a>(question: &'a Question<'a>, taken: &All<'a>) -> Choice {
    let shelf = Shelf::new(question);
    let mut lock = Lock::default();
    let mut picked = vec![];
    for (&name, t) in taken {
        let tag = match question.packages.get(name) {
            Some(Asked::Git { at, .. }) if matches!(t.from, Origin::Git(_)) => at.tag(),
            _ => None,
        };
        let entry = Locked {
            name: name.to_string(),
            version: t.candidate.version,
            from: t.from.clone(),
            tag: tag.map(Into::into),
            commit: t.candidate.commit.cloned(),
            sum: t.candidate.sum.cloned(),
        };
        let needs = needs(&shelf, taken, name);
        let change = match question.lock.get(name) {
            None => Change::New,
            Some(old) if *old == (Locked { tag: old.tag.clone(), ..entry.clone() }) => Change::Same,
            Some(old) => Change::From(old.version),
        };
        let all = shelf.all(name, &t.from, &needs).unwrap_or_default();
        picked.push(Picked {
            name: entry.name.clone(),
            version: entry.version,
            change,
            by: needs.iter().filter(|n| n.by != Some(name)).map(|n| words::who(name, n)).collect(),
            newer: newer(&shelf, taken, name, &needs, &all),
            warnings: warnings(&shelf, name, &t.candidate, &needs, &all),
        });
        lock.package.push(entry);
    }
    let gone = question.lock.package.iter().filter(|p| !taken.contains_key(p.name.as_str()));
    let mut dropped: Vec<_> = gone.map(|p| p.name.clone()).collect();
    dropped.sort();
    Choice { lock, picked, dropped }
}
fn needs<'a>(shelf: &Shelf<'a>, taken: &All<'a>, name: &str) -> Vec<Need<'a>> {
    let from = shelf.origin(name, None);
    let game = shelf.question.packages.get(name).map(|asked| {
        let wish = match asked {
            Asked::Listed { version, .. } => Some(version),
            Asked::Git { .. } | Asked::Folder(_) => None,
        };
        Need { by: None, wish, from }
    });
    let others = taken.iter().filter_map(|(by, t)| {
        let wish = t.candidate.needs.get(name)?;
        Some(Need { by: Some(*by), wish: Some(wish), from: shelf.origin(name, Some(&t.from)) })
    });
    game.into_iter().chain(others).collect()
}
fn newer(shelf: &Shelf, taken: &All, name: &str, needs: &[Need], all: &[Candidate]) -> Option<String> {
    let have = &taken.get(name)?.candidate;
    let better: Vec<_> = all
        .iter()
        .filter(|c| c.version > have.version && c.withdrawn.is_none() && !shelf.barred(name, c))
        .map(|c| (c, against(shelf, taken, name, needs, c)))
        .collect();
    let free = better.iter().find(|b| b.1.is_none());
    let (c, why) = free.or(better.first())?;
    let kept = have.locked && !shelf.question.update.raises(name);
    let end = match why {
        Some(why) => format!("but {why}"),
        None if kept => return Some(format!("{name} {} exists, skald package update {name} takes it", c.version)),
        None => "but does not go together with the other packages".into(),
    };
    Some(format!("{name} {} exists, {end}", c.version))
}
fn against(shelf: &Shelf, taken: &All, name: &str, needs: &[Need], c: &Candidate) -> Option<String> {
    let have = shelf.question.skald;
    match c.standing {
        Standing::TooNew(w) => return Some(format!("needs Skald {w}")),
        Standing::Lacks(part) => {
            return Some(format!("switches on '{}', which Skald {have} does not have", words::plain(part)));
        }
        Standing::Untested(_) => return Some(format!("nobody has tried it with Skald {have} yet")),
        Standing::Fits => {}
    }
    if let Some(need) = needs.iter().find(|n| n.by != Some(name) && !n.takes(c.version)) {
        return Some(words::who(name, need));
    }
    let from = &taken.get(name)?.from;
    c.needs.iter().filter(|n| n.0 != name && n.0 != SKALD).find_map(|(other, wish)| {
        if let Some(t) = taken.get(other.as_str()) {
            let version = t.candidate.version;
            return (!wish.takes(version)).then(|| format!("needs {other} {wish} and {other} {version} is taken"));
        }
        let from = shelf.origin(other, Some(from));
        let need = Need { by: None, wish: Some(wish), from: from.clone() };
        let all = shelf.all(other, &from, &[need]).unwrap_or_default();
        let there = all.iter().any(|c| wish.takes(c.version) && shelf.usable(other, c));
        (!there).then(|| format!("needs {} {wish}, of which no version suits", words::plain(other)))
    })
}
fn warnings(shelf: &Shelf, name: &str, have: &Candidate, needs: &[Need], all: &[Candidate]) -> Vec<String> {
    let mut out = vec![];
    let version = have.version;
    if let Some(why) = have.blocked {
        let why = words::plain(why);
        out.push(format!("{name} {version} is blocked: {why}. It is here only because game.toml allows it"));
    }
    if let Some(why) = have.withdrawn {
        let suits = |c: &&Candidate| !c.locked && needs.iter().all(|n| n.takes(c.version)) && shelf.usable(name, c);
        let end = match all.iter().find(suits) {
            Some(c) => format!("skald package update {name} takes {}", c.version),
            None => "There is no other version yet that suits".into(),
        };
        out.push(format!("{name} {version} was withdrawn: {}. {end}", words::plain(why)));
    }
    if let Standing::Untested(_) = have.standing {
        out.push(words::untested(name, have, shelf.question.skald));
    }
    out
}

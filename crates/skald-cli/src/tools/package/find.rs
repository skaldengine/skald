use super::{
    add::told,
    shop::{Shop, texts},
    stock::place,
};
use anyhow::{Result, bail};
use skald_core::scene::object::closest;
use skald_edit::{
    Value,
    actions::{Answer, Args},
    json,
};
use skald_fetch::LIST_OF_EXAMPLES;
use skald_packages::{
    Package, Packages, all_in,
    choose::{SKALD, problem},
    contents::Contents,
    index::{Listed, Published},
    manifest::{Kind, NATIVE, skald},
};
use std::{cmp::Reverse, collections::BTreeSet};

const MOST: usize = 10;

fn why_not(p: &Published) -> Option<String> {
    let blocked = p.blocked.as_ref().map(|why| format!("blocked: {why}"));
    let withdrawn = || p.withdrawn.as_ref().map(|why| format!("withdrawn: {why}"));
    blocked.or_else(withdrawn).or_else(|| problem(p, skald(), NATIVE))
}
pub fn newest(listed: &Listed) -> Option<(&Published, Option<String>)> {
    let mut all: Vec<&Published> = listed.versions.iter().collect();
    all.sort_by_key(|p| Reverse(p.version));
    let first = *all.first()?;
    let good = all.into_iter().find(|p| why_not(p).is_none());
    Some(good.map_or_else(|| (first, why_not(first)), |p| (p, None)))
}
pub fn search(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let text = texts(args, "text").join(" ").to_lowercase();
    let words: Vec<&str> = text.split_whitespace().collect();
    let kind = Kind::from(args.text("kind").unwrap_or("package").to_string());
    let here: BTreeSet<String> = shop.state().map(|s| s.packages.into_keys().collect()).unwrap_or_default();
    let lists = match args.text("from") {
        Some(list) => vec![list.into()],
        None if kind == Kind::Example => vec![LIST_OF_EXAMPLES.into()],
        None => shop.source.names(),
    };
    let (mut hits, mut left_out, mut warnings, mut loaded) = (vec![], 0, vec![], 0);
    for list in &lists {
        let got = match shop.source.list(list) {
            Ok(got) => got,
            Err(e) if lists.len() == 1 => return Err(e),
            Err(e) => {
                warnings.push(format!("{}: {e:#}", place(list)));
                continue;
            }
        };
        loaded += 1;
        warnings.extend(got.warnings);
        for listed in got.index.packages.iter().filter(|p| p.kind == kind) {
            let Some(rank) = rank(listed, &words, args.text("tag")) else { continue };
            let Some((p, why)) = newest(listed) else { continue };
            if why.is_some() && !args.yes("all") {
                left_out += 1;
                continue;
            }
            let ours = list == SKALD || list == LIST_OF_EXAMPLES;
            let official = p.official && ours;
            let mut hit = about(listed, p, official);
            if !ours {
                hit["from"] = json!(list);
            }
            if let Some(why) = why {
                hit["why_not"] = json!(why);
            }
            if here.contains(&listed.name) {
                hit["in_game"] = json!(true);
            }
            hits.push(((!official, rank, listed.name.clone()), hit));
        }
    }
    if loaded == 0 {
        bail!("{}", warnings.join(". "));
    }
    hits.sort_by(|a, b| a.0.cmp(&b.0));
    let mut answer = Answer::with("found", hits.into_iter().map(|h| h.1).collect());
    if left_out > 0 {
        let text = format!("{left_out} that do not suit Skald {}, --all shows them", skald());
        answer.more.insert("left_out".into(), json!(text));
    }
    answer.warnings = warnings;
    Ok(answer)
}
fn rank(p: &Listed, words: &[&str], tag: Option<&str>) -> Option<usize> {
    let tags: Vec<String> = p.tags.iter().map(|t| t.to_lowercase()).collect();
    if tag.is_some_and(|t| !tags.contains(&t.to_lowercase())) {
        return None;
    }
    let title = p.title.to_lowercase();
    let rest = format!("{} {}", p.about.to_lowercase(), tags.join(" "));
    let one = |w: &&str| match () {
        _ if p.name == *w || title == *w => Some(0),
        _ if p.name.contains(*w) || title.contains(*w) => Some(1),
        _ if rest.contains(*w) => Some(2),
        _ => None,
    };
    words.iter().map(one).sum()
}
fn about(listed: &Listed, p: &Published, official: bool) -> Value {
    let mut out = json!({
        "name": listed.name,
        "version": p.version,
        "title": listed.title,
        "about": listed.about,
        "by": listed.owner,
        "official": official,
        "licence": listed.licence,
        "tags": listed.tags,
    });
    out.as_object_mut().into_iter().for_each(|o| o.retain(|_, v| !matches!(v, Value::String(t) if t.is_empty())));
    out
}
pub fn show(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let name = args.text("name").unwrap_or_default();
    let mut answer = Answer::default();
    let local = local(shop, name);
    let from = local.as_ref().and_then(|p| Some(p.locked.as_ref()?.from.to_string()));
    let from = from.filter(|f| shop.source.names().contains(f));
    let list = args.text("from").map(String::from).or(from).unwrap_or_else(|| SKALD.into());
    let mut near = String::new();
    match shop.source.list(&list) {
        Err(e) if local.is_none() => return Err(e),
        Err(e) => answer.warnings.push(format!("{e:#}")),
        Ok(got) => {
            answer.warnings.extend(got.warnings);
            match got.index.get(name) {
                Some(listed) => listed_in(&mut answer, listed, &list),
                None => {
                    let close = closest(name, got.index.packages.iter().map(|p| p.name.as_str()));
                    near = close.map(|n| format!(", did you mean '{n}'?")).unwrap_or_default();
                }
            }
        }
    }
    if let Some(p) = &local {
        let contents = Contents::read(&p.dir)?;
        let read = Some(p.dir.join("README.md")).filter(|f| f.is_file());
        let mut here = json!({"version": p.info.version, "folder": told(&p.dir), "brings": contents.brings});
        here["bytes"] = json!(contents.bytes);
        here["from"] = json!(p.locked.as_ref().map_or("folder".into(), |l| l.from.to_string()));
        if let Some(read) = read {
            here["read"] = json!(told(&read));
        }
        answer.more.insert("here".into(), here);
        for (key, value) in [("about", &p.info.about), ("licence", &p.info.licence), ("name", &p.info.name)] {
            answer.more.entry(key).or_insert_with(|| json!(value));
        }
        answer.more.entry("needs").or_insert_with(|| json!(p.info.needs));
        answer.more.entry("uses").or_insert_with(|| json!(contents.all_uses(&p.info)));
    }
    if answer.more.is_empty() {
        bail!("there is no package '{name}' in {}{near}", place(&list));
    }
    Ok(answer)
}
fn listed_in(answer: &mut Answer, listed: &Listed, list: &str) {
    let Some((p, why)) = newest(listed) else { return };
    if let Value::Object(all) = about(listed, p, p.official && list == SKALD) {
        answer.more.extend(all);
    }
    let mut put = |key: &str, value: Value| drop(answer.more.insert(key.into(), value));
    put("bytes", json!(p.archive.size));
    put("needs", json!(p.needs));
    put("brings", json!(p.brings));
    put("uses", json!(p.uses));
    put("switches_on", json!(p.native));
    if !listed.home.is_empty() {
        put("home", json!(listed.home));
    }
    if let Some(why) = why {
        put("why_not", json!(why));
    }
    let mut all: Vec<&Published> = listed.versions.iter().collect();
    all.sort_by_key(|p| Reverse(p.version));
    let one = |p: &&Published| match why_not(p) {
        Some(why) => json!({"version": p.version, "why_not": why}),
        None => json!({"version": p.version}),
    };
    put("versions", all.iter().take(MOST).map(one).collect());
}
fn local(shop: &mut Shop, name: &str) -> Option<Package> {
    let homes = shop.places().map_or_else(|_| vec![shop.root.join("packages")], |p| p.homes());
    let folder = || homes.iter().flat_map(|h| all_in(h)).flatten().find(|p| p.info.name == name);
    used(shop, name).unwrap_or_default().or_else(folder)
}
fn used(shop: &mut Shop, name: &str) -> Result<Option<Package>> {
    let (state, places) = (shop.state()?, shop.places()?);
    let packs = Packages::take(&places, &state.packages, &state.lock)?;
    Ok(packs.list.iter().find(|p| p.info.name == name).cloned())
}

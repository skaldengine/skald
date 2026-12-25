use super::{
    add::told,
    shop::{Shop, State, value},
    stock::{Goal, Stock},
};
use anyhow::{Result, bail};
use skald_edit::{
    Value,
    actions::{Answer, Args},
    json,
};
use skald_packages::{
    Packages, Places, all_in,
    choose::{Choice, Update},
};
use std::{collections::BTreeSet, path::Path};

const MOST: usize = 20;

pub fn list(shop: &mut Shop, _: &Args) -> Result<Answer> {
    let mut answer = Answer::default();
    if shop.game.is_ok() {
        let (state, places) = (shop.state()?, shop.places()?);
        let all = used(shop, &state, &places, &mut answer.warnings);
        answer.more.insert("packages".into(), json!(all));
    }
    let folders = folders(shop, &mut answer.warnings);
    if !folders.is_empty() || shop.game.is_err() {
        answer.more.insert("folders".into(), json!(folders));
    }
    Ok(answer)
}
fn used(shop: &Shop, state: &State, places: &Places, warnings: &mut Vec<String>) -> Vec<Value> {
    let packs = Packages::take(places, &state.packages, &state.lock);
    let packs = packs.inspect_err(|e| warnings.push(format!("{e:#}"))).ok();
    let choice = chosen(shop, state, warnings).inspect_err(|e| warnings.push(format!("{e:#}"))).ok();
    let there = packs.iter().flat_map(|p| p.list.iter());
    let names = there.map(|p| &p.info.name).chain(state.packages.keys());
    let names: BTreeSet<&String> = names.chain(state.lock.package.iter().map(|l| &l.name)).collect();
    let one = |name: &String| {
        let p = packs.as_ref().and_then(|p| p.list.iter().find(|p| p.info.name == *name));
        let locked = state.lock.get(name);
        let mut out = json!({ "name": name });
        match (p, locked) {
            (Some(p), _) => {
                out["version"] = json!(p.info.version);
                out["about"] = json!(p.info.about);
                out["folder"] = json!(told(&p.dir));
                out["from"] = json!(p.locked.as_ref().map_or("folder".into(), |l| l.from.to_string()));
            }
            (None, Some(l)) => {
                out["version"] = json!(l.version);
                out["from"] = json!(l.from.to_string());
            }
            (None, None) => {}
        }
        if let Some(asked) = state.packages.get(name) {
            out["asked"] = value(asked);
        }
        let by = packs.iter().flat_map(|p| p.list.iter()).filter(|p| p.info.needs.contains_key(name));
        let by: Vec<&String> = by.map(|p| &p.info.name).collect();
        if !by.is_empty() {
            out["needed_by"] = json!(by);
        }
        let picked = choice.as_ref().and_then(|c| c.picked.iter().find(|p| p.name == *name));
        if let Some(newer) = picked.and_then(|p| p.newer.as_ref()) {
            out["newer"] = json!(newer);
        }
        out
    };
    let out = names.into_iter().map(one).collect();
    warnings.extend(choice.iter().flat_map(|c| c.picked.iter()).flat_map(|p| p.warnings.clone()));
    out
}
fn chosen(shop: &Shop, state: &State, warnings: &mut Vec<String>) -> Result<Choice> {
    let goal = Goal { packages: &state.packages, state, update: &Update::Nothing, untested: false };
    let stock = Stock::gather(shop, goal)?;
    warnings.extend(stock.warnings.iter().cloned());
    stock.choose(goal)
}
fn folders(shop: &Shop, warnings: &mut Vec<String>) -> Vec<Value> {
    let root = &shop.root;
    let games: Vec<(String, _)> = root.games().into_iter().map(|g| (g.clone(), root.game(&g))).collect();
    let named = |game: &Path| {
        let text = std::fs::read_to_string(game.join("game.toml")).unwrap_or_default();
        let table = text.parse::<toml::Table>().unwrap_or_default();
        let packages = table.get("packages").and_then(toml::Value::as_table);
        packages.map(|p| p.keys().cloned().collect::<Vec<_>>()).unwrap_or_default()
    };
    let used: Vec<(&String, Vec<String>)> = games.iter().map(|(name, dir)| (name, named(dir))).collect();
    let shared = (!root.is_single()).then(|| (root.join("packages"), None));
    let own = games.iter().map(|(name, dir)| (dir.join("packages"), Some(name)));
    let mut out = vec![];
    for (home, only) in shared.into_iter().chain(own) {
        for p in all_in(&home) {
            let p = match p {
                Ok(p) => p,
                Err(e) => {
                    warnings.push(format!("{e:#}"));
                    continue;
                }
            };
            let uses = |u: &&(&String, Vec<String>)| u.1.contains(&p.info.name) && only.is_none_or(|o| o == u.0);
            let by: Vec<&String> = used.iter().filter(uses).map(|u| u.0).collect();
            let mut one = json!({"name": p.info.name, "version": p.info.version, "about": p.info.about});
            one["folder"] = json!(told(&p.dir));
            one["used_by"] = json!(by);
            out.push(one);
        }
    }
    out
}
pub fn why(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let name = args.text("name").unwrap_or_default();
    let (state, places) = (shop.state()?, shop.places()?);
    let packs = Packages::take(&places, &state.packages, &state.lock)?;
    let Some(p) = packs.list.iter().find(|p| p.info.name == name) else {
        bail!("this game does not use '{name}'. 'skald package list' shows what it uses");
    };
    let mut answer = Answer::with("name", json!(name));
    answer.more.insert("version".into(), json!(p.info.version));
    let mut by = vec![];
    if let Some(asked) = state.packages.get(name) {
        let wish = asked.wish().map_or_else(|| value(asked).to_string(), |w| w.to_string());
        by.push(format!("game.toml names {name} {wish}"));
    }
    let needs = packs.list.iter().filter_map(|q| Some((q, q.info.needs.get(name)?)));
    by.extend(needs.map(|(q, wish)| format!("{} {} needs {name} {wish}", q.info.name, q.info.version)));
    answer.more.insert("because".into(), json!(by));
    answer.more.insert("ways".into(), json!(ways(&packs, &state, name)));
    Ok(answer)
}
fn ways(packs: &Packages, state: &State, name: &str) -> Vec<Vec<String>> {
    let (mut out, mut open) = (vec![], vec![vec![name.to_string()]]);
    while let Some(way) = open.pop() {
        let last = &way[way.len() - 1];
        if state.packages.contains_key(last) {
            out.push(["game.toml".to_string()].into_iter().chain(way.iter().rev().cloned()).collect());
        }
        for p in packs.list.iter().filter(|p| p.info.needs.contains_key(last) && !way.contains(&p.info.name)) {
            open.push(way.iter().cloned().chain([p.info.name.clone()]).collect());
        }
        if out.len() + open.len() > MOST {
            out.truncate(MOST);
            break;
        }
    }
    out
}

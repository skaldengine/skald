use super::{
    shop::{Shop, State, Wants, changed},
    stock::{Goal, Stock},
    uses::Names,
};
use anyhow::{Result, bail, ensure};
use skald_edit::{
    actions::{Answer, Args},
    json,
};
use skald_packages::{Lock, Package, Packages, Places, choose::Update};
use std::collections::BTreeSet;

pub fn remove(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let state = shop.state()?;
    let places = shop.places()?;
    let name = args.text("name").unwrap_or_default();
    let before = Packages::take(&places, &state.packages, &state.lock).ok();
    if !state.packages.contains_key(name) {
        let all = before.iter().flat_map(|p| p.list.iter());
        let by: Vec<&str> = all.filter(|p| p.info.needs.contains_key(name)).map(|p| p.info.name.as_str()).collect();
        ensure!(!by.is_empty(), "this game does not use '{name}'. 'skald package list' shows what it uses");
        bail!("game.toml does not name '{name}', it is there because {} needs it. Remove that one", by.join(" and "));
    }
    let mut packages = state.packages.clone();
    packages.remove(name);
    let (after, lock) = rest(shop, &places, &state, &packages)?;
    let is_gone = |p: &&Package| !after.list.iter().any(|q| q.info.name == p.info.name);
    let gone: Vec<&Package> = before.iter().flat_map(|p| p.list.iter()).filter(is_gone).collect();
    let uses = Names::of(&gone, &after, &places.game).seen(&places.game);
    ensure!(
        uses.is_empty() || args.yes("anyway"),
        "the game still uses {name}: {}. Change that first, or say --anyway",
        uses.join(", ")
    );
    let mut answer = Answer { changed: changed(&state, &packages, &lock), ..Answer::default() };
    let dropped = state.lock.package.iter().map(|l| l.name.as_str()).filter(|n| lock.get(n).is_none());
    let names: BTreeSet<&str> = gone.iter().map(|p| p.info.name.as_str()).chain(dropped).collect();
    if let Some(by) = after.list.iter().find(|p| p.info.needs.contains_key(name)) {
        answer.warnings.push(format!("{name} stays, because {} needs it", by.info.name));
    }
    answer.more.insert("removed".into(), json!(names));
    if !uses.is_empty() {
        answer.warnings.push(format!("still used in {}", uses.join(", ")));
    }
    if places.game.join("packages").join(name).is_dir() {
        answer.warnings.push(format!("the folder packages/{name} is yours and stays. Delete it if you do not need it"));
    }
    if args.yes("dry") {
        answer.more.insert("dry".into(), json!(true));
        return Ok(answer);
    }
    let label = format!("Remove {name}");
    shop.write(&label, &state, &packages, &lock)?;
    answer.undo = Some(label);
    Ok(answer)
}
fn rest(shop: &Shop, places: &Places, state: &State, packages: &Wants) -> Result<(Packages, Lock)> {
    let mut lock = state.lock.clone();
    if let Ok(packs) = Packages::take(places, packages, &lock) {
        lock.package.retain(|l| packs.list.iter().any(|p| p.info.name == l.name));
        return Ok((packs, lock));
    }
    let goal = Goal { packages, state, update: &Update::Nothing, untested: false };
    let stock = Stock::gather(shop, goal)?;
    let lock = stock.choose(goal)?.lock;
    let packs = Packages::take(places, packages, &lock).unwrap_or_default();
    Ok((packs, lock))
}

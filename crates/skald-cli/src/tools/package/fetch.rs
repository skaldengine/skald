use super::{
    deal::{Deal, settle},
    shop::{Shop, State},
    stock::{Goal, Stock, list_of},
};
use anyhow::Result;
use skald_edit::{
    actions::{Answer, Args},
    json,
};
use skald_packages::{Lock, Locked, Packages, Places, choose::Update, source::Origin};

pub fn fetch(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let state = shop.state()?;
    let places = shop.places()?;
    if let Some(answer) = as_locked(shop, &places, &state, args.yes("dry"))? {
        return Ok(answer);
    }
    let packages = state.packages.clone();
    let update = Update::Nothing;
    let goal = Goal { packages: &packages, state: &state, update: &update, untested: args.yes("untested") };
    let stock = Stock::gather(shop, goal)?;
    let choice = stock.choose(goal)?;
    let deal = Deal { label: "Fetch packages".into(), packages: state.packages.clone(), choice, stock: &stock };
    Ok(settle(shop, &state, deal, args)?.0)
}
fn as_locked(shop: &Shop, places: &Places, state: &State, dry: bool) -> Result<Option<Answer>> {
    let suits = |l: &&Locked| state.packages.get(&l.name).is_none_or(|asked| l.answers(asked));
    let missing = |l: &&Locked| places.own(&l.name).is_none() && places.kept(l).is_none();
    let wanted: Vec<&Locked> = state.lock.package.iter().filter(|l| l.from != Origin::Folder).filter(suits).collect();
    let lock = Lock { package: wanted.iter().copied().filter(missing).cloned().collect(), ..Lock::default() };
    let mut stock = Stock::default();
    for l in &lock.package {
        let Some(list) = list_of(&l.from) else { continue };
        stock.fill(shop, list)?;
        let allowed = state.allow_blocked.iter().any(|a| a.name == l.name && a.version == l.version);
        let good = stock.published(l).is_some_and(|(_, p)| l.sum.as_ref() == Some(&p.sum));
        let blocked = stock.published(l).is_some_and(|(_, p)| p.blocked.is_some());
        if !good || blocked && !allowed {
            return Ok(None);
        }
    }
    let names: Vec<String> = lock.package.iter().map(|l| format!("{} {}", l.name, l.version)).collect();
    if dry && !names.is_empty() {
        let mut answer = Answer::with("would_load", json!(names));
        answer.more.insert("dry".into(), json!(true));
        answer.warnings = stock.warnings;
        return Ok(Some(answer));
    }
    stock.load(shop, places, &lock)?;
    if Packages::take(places, &state.packages, &state.lock).is_err() {
        return Ok(None);
    }
    let mut answer = Answer::with("loaded", json!(names));
    answer.more.insert("there".into(), json!(wanted.len()));
    answer.warnings = stock.warnings;
    Ok(Some(answer))
}

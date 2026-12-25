use super::{
    add::series,
    deal::{Deal, settle},
    shop::{Shop, State, Wants},
    stock::{Goal, Stock},
    what::narrow,
};
use anyhow::{Result, ensure};
use skald_edit::actions::{Answer, Args};
use skald_packages::{
    choose::{SKALD, Update},
    source::Asked,
};
use std::collections::BTreeSet;

pub fn update(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let state = shop.state()?;
    let name = args.text("name");
    if let Some(name) = name {
        let there = state.packages.contains_key(name) || state.lock.get(name).is_some();
        ensure!(there, "this game does not use '{name}'. 'skald package list' shows what it uses");
    }
    let update = name.map_or(Update::All, |n| Update::Only(BTreeSet::from([n.to_string()])));
    let untested = args.yes("untested");
    let mut packages = state.packages.clone();
    let stock = Stock::gather(shop, Goal { packages: &packages, state: &state, update: &update, untested })?;
    if args.yes("major") {
        raise(&stock, &state, &mut packages, &update, untested);
    }
    let choice = stock.choose(Goal { packages: &packages, state: &state, update: &update, untested })?;
    let label = format!("Update {}", name.unwrap_or("packages"));
    let mut answer = settle(shop, &state, Deal { label, packages, choice, stock: &stock }, args)?.0;
    let places = shop.places()?;
    let own = state.packages.keys().filter(|n| update.raises(n) && places.own(n).is_some());
    answer.warnings.extend(own.map(|n| format!("{n} is a folder of yours, it stays as it is")));
    Ok(answer)
}
fn raise(stock: &Stock, state: &State, packages: &mut Wants, update: &Update, untested: bool) {
    for (name, asked) in &state.packages {
        let Asked::Listed { version, from } = asked else { continue };
        let list = from.as_deref().unwrap_or(SKALD);
        if !update.raises(name) || stock.found.contains_key(name) {
            continue;
        }
        let Some(listed) = stock.lists.get(list).and_then(|l| l.get(name)) else { continue };
        for wish in series(listed).into_iter().filter(|w| w.floor() > version.floor()) {
            let mut more = packages.clone();
            more.insert(name.clone(), Asked::Listed { version: wish, from: from.clone() });
            let Ok(choice) = stock.choose(Goal { packages: &more, state, update, untested }) else { continue };
            if let Some(l) = choice.lock.get(name) {
                packages.insert(name.clone(), Asked::Listed { version: narrow(l.version), from: from.clone() });
                break;
            }
        }
    }
}

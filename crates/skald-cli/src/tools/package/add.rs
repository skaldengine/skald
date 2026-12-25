use super::{
    deal::{Deal, settle},
    shop::{Shop, State, Wants, texts},
    stock::{Goal, Stock, place},
    what::{self, Wanted, narrow},
};
use anyhow::{Result, anyhow, bail, ensure};
use skald_core::scene::object::closest;
use skald_edit::{
    actions::{Answer, Args},
    json,
};
use skald_packages::{
    Version, Wish,
    choose::{SKALD, Update},
    index::Listed,
    manifest::Kind,
    source::Asked,
};
use std::path::Path;

pub fn add(shop: &mut Shop, args: &Args) -> Result<Answer> {
    let state = shop.state()?;
    let whats = texts(args, "what");
    ensure!(!whats.is_empty(), "say what to add: a name, name@1.2, an address or a folder");
    let single = ["tag", "rev", "name"].iter().all(|k| args.text(k).is_none());
    ensure!(whats.len() == 1 || single, "--tag, --rev and --name belong to one address, add the others on their own");
    let wanted = whats.iter().map(|w| what::read(shop, w, args)).collect::<Result<Vec<_>>>()?;
    let mut packages = state.packages.clone();
    for w in &wanted {
        let old = state.packages.get(&w.name);
        let same = old.is_some() && (!w.exact || w.asked.as_ref() == old);
        ensure!(!same, "game.toml already names '{0}'. 'skald package update {0}' takes a newer version", w.name);
        let any = || Asked::Listed { version: narrow(Version([0, 0, 0])), from: w.list.clone() };
        packages.insert(w.name.clone(), w.asked.clone().unwrap_or_else(any));
    }
    let (update, untested) = (Update::Nothing, args.yes("untested"));
    let stock = Stock::gather(shop, Goal { packages: &packages, state: &state, update: &update, untested })?;
    let open: Vec<&Wanted> = wanted.iter().filter(|w| w.asked.is_none()).collect();
    for w in &open {
        packages.remove(&w.name);
    }
    for w in open {
        let asked = newest(&stock, &state, &packages, w, untested)?;
        packages.insert(w.name.clone(), asked);
    }
    let choice = stock.choose(Goal { packages: &packages, state: &state, update: &update, untested })?;
    let names: Vec<&str> = wanted.iter().map(|w| w.name.as_str()).collect();
    let label = format!("Add {}", names.join(", "));
    let (mut answer, packs) = settle(shop, &state, Deal { label, packages, choice, stock: &stock }, args)?;
    let first = packs.as_ref().and_then(|p| p.list.iter().find(|p| p.info.name == names[0]));
    if let Some(read) = first.map(|p| p.dir.join("README.md")).filter(|f| f.is_file()) {
        answer.more.insert("read".into(), json!(told(&read)));
    }
    Ok(answer)
}
pub fn told(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
fn newest(stock: &Stock, state: &State, packages: &Wants, w: &Wanted, untested: bool) -> Result<Asked> {
    let (name, list) = (&w.name, w.list.as_deref().unwrap_or(SKALD));
    let Some(index) = stock.lists.get(list) else {
        bail!("{name} is a folder packages/{name} already, and that counts before every list. Leave --from out")
    };
    let Some(listed) = index.get(name) else {
        let near = closest(name, index.packages.iter().map(|p| p.name.as_str()));
        let near = near.map(|n| format!(", did you mean '{n}'?")).unwrap_or(".".into());
        bail!(
            "there is no package '{name}' in {}{near} 'skald package search' shows what there is, 'skald package new \
             {name}' begins one of your own",
            place(list)
        );
    };
    ensure!(listed.kind == Kind::Package, "'{name}' is not a package but a whole game to begin with");
    let try_with = |version: &Wish| {
        let asked = Asked::Listed { version: version.clone(), from: w.list.clone() };
        let mut packages = packages.clone();
        packages.insert(name.clone(), asked);
        let update = Update::Nothing;
        stock.choose(Goal { packages: &packages, state, update: &update, untested })
    };
    let mut first = None;
    for version in series(listed) {
        match try_with(&version) {
            Ok(choice) => {
                let version = choice.lock.get(name).map_or(version, |l| narrow(l.version));
                return Ok(Asked::Listed { version, from: w.list.clone() });
            }
            Err(e) => drop(first.get_or_insert(e)),
        }
    }
    let why = first.unwrap_or_else(|| anyhow!("{} has no version of it yet", place(list)));
    Err(why.context(format!("{name} was not added")))
}
pub fn series(listed: &Listed) -> Vec<Wish> {
    let mut all: Vec<Version> = listed.versions.iter().map(|v| v.version).collect();
    all.sort_by_key(|v| std::cmp::Reverse(*v));
    let mut out: Vec<Wish> = vec![];
    for Version([a, b, _]) in all {
        let wish = if a == 0 { narrow(Version([a, b, 0])) } else { Wish::of(&a.to_string()).expect("a number") };
        if out.last() != Some(&wish) {
            out.push(wish);
        }
    }
    out
}

use super::{
    card::{self, Card},
    shop::{Shop, State, Wants, changed},
    stock::Stock,
};
use anyhow::{Result, ensure};
use skald_edit::{
    Value,
    actions::{Answer, Args},
    json,
};
use skald_packages::{
    Packages,
    choose::{Change, Choice},
    source::Origin,
};

pub struct Deal<'a> {
    pub label: String,
    pub packages: Wants,
    pub choice: Choice,
    pub stock: &'a Stock,
}

pub fn settle(shop: &mut Shop, state: &State, deal: Deal, args: &Args) -> Result<(Answer, Option<Packages>)> {
    let Deal { label, packages, choice, stock } = deal;
    let places = shop.places()?;
    let cards = card::new(stock, &places, &choice, &|name| packages.contains_key(name))?;
    let asking = card::asking(stock, &places, state, &choice.lock, &cards)?;
    let (dry, yes) = (args.yes("dry"), args.yes("yes"));
    if !asking.is_empty() && !yes && !dry {
        let mut answer = Answer::with("ask", json!(cards));
        answer.more.insert("how".into(), json!("Nothing was changed. Show this to the user, then try again with yes"));
        answer.warnings = stock.warnings.clone();
        return Ok((answer, None));
    }
    let mut answer = Answer { changed: changed(state, &packages, &choice.lock), ..Answer::default() };
    let mut put = |key: &str, all: Vec<Value>| {
        if !all.is_empty() {
            answer.more.insert(key.into(), Value::Array(all));
        }
    };
    put("installed", installed(state, &packages, &choice, &cards, stock));
    put("removed", choice.dropped.iter().map(|n| json!(n)).collect());
    put("newer", choice.picked.iter().filter_map(|p| p.newer.as_ref()).map(|n| json!(n)).collect());
    answer.warnings = stock.warnings.clone();
    answer.warnings.extend(choice.picked.iter().flat_map(|p| p.warnings.clone()));
    if dry {
        answer.more.insert("dry".into(), json!(true));
        if !asking.is_empty() {
            answer.more.insert("would_ask".into(), json!(asking));
        }
        return Ok((answer, None));
    }
    if !cards.is_empty() && !shop.shown {
        (shop.say)(card::text(&cards).trim_end());
    }
    stock.load(shop, &places, &choice.lock)?;
    let packs = Packages::take(&places, &packages, &choice.lock)?;
    answer.warnings.extend(unsaid(&packs, &cards)?);
    answer.warnings.extend(packs.clashes());
    shop.write(&label, state, &packages, &choice.lock)?;
    answer.undo = shop.project()?.is_dirty().then_some(label);
    Ok((answer, Some(packs)))
}
fn installed(state: &State, packages: &Wants, choice: &Choice, cards: &[Card], stock: &Stock) -> Vec<Value> {
    let is_new = |name: &str, change: Change, from: &Origin| {
        change == Change::New && !(*from == Origin::Folder && state.packages.contains_key(name))
    };
    let one = |name: &str| {
        let locked = choice.lock.get(name)?;
        let card = cards.iter().find(|c| c.name == name);
        Some(match card {
            Some(card) => json!(card),
            None => {
                let uses = stock.found.get(name).map(|f| &f.manifest.uses).filter(|u| !u.is_empty());
                let mut one = json!({"name": name, "version": locked.version, "from": locked.from});
                if let Some(uses) = uses {
                    one["uses"] = json!(uses);
                }
                one
            }
        })
    };
    let from = |name: &str| choice.lock.get(name).map(|l| l.from.clone());
    let mut new: Vec<_> =
        choice.picked.iter().filter(|p| from(&p.name).is_some_and(|from| is_new(&p.name, p.change, &from))).collect();
    new.sort_by_key(|p| !packages.contains_key(&p.name));
    new.iter().filter_map(|p| one(&p.name)).collect()
}
fn unsaid(packs: &Packages, cards: &[Card]) -> Result<Vec<String>> {
    let mut out = vec![];
    for card in cards {
        let Some(p) = packs.list.iter().find(|p| p.info.name == card.name) else { continue };
        let more: Vec<&str> = p.info.uses.iter().filter(|u| !card.uses.contains(u)).map(String::as_str).collect();
        if more.is_empty() {
            continue;
        }
        let text =
            format!("{} {} may use the {}, but its list does not say so", card.name, card.version, more.join(", "));
        ensure!(card.official, "{text}. Nothing was changed, tell whoever keeps the list");
        out.push(text);
    }
    Ok(out)
}

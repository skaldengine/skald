use super::{
    place::{Names, before, first, read},
    some,
    write::{spoken, tops},
};
use crate::{
    Project,
    actions::{Answer, Args, object::what},
};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_screen::{Block, Change, Kind, Screen};

const BOXES: &[Kind] = &[Kind::Column, Kind::Row, Kind::Stack, Kind::Grid, Kind::Scroll, Kind::Panel];
const PLACE: &[&str] = &["at", "valign", "left", "top"];
const FREE: &[&str] = &["anchor", "x", "y", "room"];

pub(super) fn group(p: &mut Project, s: &Screen, args: &Args) -> Result<Answer> {
    let mut all = tops(s, some(s, &what(args))?);
    all.sort();
    let word = args.text("kind").unwrap_or("column");
    let known = || BOXES.iter().map(|k| k.name()).collect::<Vec<_>>().join(", ");
    let kind = BOXES.iter().copied().find(|k| k.name() == word);
    let kind = kind.with_context(|| format!("blocks are put into one of these: {}, not into '{word}'", known()))?;
    let up = s.blocks[all[0]].up;
    let same = all.iter().all(|i| s.blocks[*i].up == up);
    ensure!(same, "these blocks do not stand in the same block. Bring them together with 'object move' first");
    let name = args.text("name").unwrap_or(word).trim();
    ensure!(!name.contains('/'), "a name has no '/', the new block stands where the first one stood");
    let new = Names::join(up.map(|up| s.blocks[up].name.as_str()), name);
    let after = before(s, all[0], &all);
    let mut changes = vec![Change::Add { block: new.clone(), kind, after: after.clone() }];
    if after.is_none() {
        changes.push(Change::Order { block: new.clone(), after: None });
    }
    let set = |block: &str, key: &str, value| Change::Set { block: block.into(), key: key.into(), value };
    let room = |key: &str| !matches!(key, "w" | "h") || kind == Kind::Scroll;
    changes.extend(first(kind).iter().filter(|(k, _)| room(k)).map(|(k, text)| set(&new, k, read(text))));
    let blocks: Vec<&Block> = all.iter().map(|i| &s.blocks[*i]).collect();
    let free = blocks.iter().all(|b| b.values.contains_key("anchor"));
    for key in PLACE.iter().chain(FREE.iter().filter(|_| free)) {
        let own: Vec<&&Block> = blocks.iter().filter(|b| b.values.contains_key(*key)).collect();
        changes.extend(own.first().map(|b| set(&new, key, b.values.get(*key).cloned())));
        changes.extend(own.iter().map(|b| set(&b.name, key, None)));
    }
    for key in ["w", "h"] {
        let shares = |b: &&&Block| b.values.get(key).is_some_and(|v| v.as_str().is_some_and(|v| !v.contains('{')));
        let own: Vec<&&Block> = blocks.iter().filter(shares).collect();
        changes.extend(own.first().map(|b| set(&new, key, b.values.get(key).cloned())));
        changes.extend(own.iter().filter(|b| is_part(b, key)).map(|b| set(&b.name, key, Some("grow".into()))));
    }
    changes
        .extend(blocks.iter().map(|b| Change::Rename { block: b.name.clone(), to: Names::join(Some(&new), b.last()) }));
    let label = match &blocks[..] {
        [one] => format!("Put {} into a {kind}", one.name),
        all => format!("Put {} blocks into a {kind}", all.len()),
    };
    p.change_screen(&s.file, &label, &changes)?;
    let within = all.iter().flat_map(|i| s.below(*i));
    let warnings = within.flat_map(|i| spoken(p, &s.blocks[i].name)).collect();
    Ok(Answer { warnings, ..Answer::with("path", json!(new)) })
}
fn is_part(b: &Block, key: &str) -> bool {
    b.values.get(key).and_then(|v| v.as_str()).is_some_and(|v| v.ends_with('%'))
}

use super::{
    Told,
    list::*,
    place::{Place, Script},
    tables::every,
};
use crate::text::{Edits, Page, Span};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};

type Pages = BTreeMap<String, Page>;

const HANDS: &str = "the main figure is called 'hero' since Skald 0.3.0. Here it is not clear whether 'held' means the \
    figure, so nothing was renamed: call it 'hero' everywhere yourself, or leave it, Skald still finds it";
const SAVES: &str = "the main figure is called 'hero' now, before it was 'held'. A game that somebody saved before \
    does not know the new name: rename it in scripts/migrate.luau, see skald docs saving";

pub fn names(pages: &Pages) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for (file, page) in pages {
        if file.ends_with(".luau") {
            let script = Script::read(&page.text);
            let given = |i: &usize| script.place(*i) == Place::Given("name");
            let named = (0..script.code.len()).filter(|i| script.code.string(*i).is_some()).filter(given);
            all.extend(named.filter_map(|i| script.code.string(i)).map(String::from));
        } else if scene(file) {
            every(page, &mut |way: &[&str], _: Span, said: &str| {
                if way.last() == Some(&"name") {
                    all.insert(said.into());
                }
            });
        }
    }
    all
}
fn scene(file: &str) -> bool {
    file.starts_with("scenes/") || file.starts_with("prefabs/")
}
fn tells(file: &str) -> bool {
    let folder = ["cutscenes/", "dialogue/", "quests/", "net/"].iter().any(|f| file.starts_with(f));
    scene(file) || folder || matches!(file, "playtest.toml" | "net.toml")
}

pub fn rename(pages: &mut Pages, told: &Told) -> Result<()> {
    if !told.names.contains(HERO.0) || told.names.contains(HERO.1) {
        return Ok(());
    }
    let mut found: Vec<(String, Vec<Use>)> = vec![];
    for (file, page) in pages.iter() {
        let uses = if file.ends_with(".luau") { script(page) } else { table(page, file) };
        found.push((file.clone(), uses));
    }
    let clear = found.iter().all(|(_, uses)| uses.iter().all(|u| u.new.is_some()));
    let mut first = true;
    for (file, uses) in found {
        let (Some(page), mut edits) = (pages.get_mut(&file), Edits::default()) else { continue };
        for one in uses {
            match one.new {
                Some(new) if clear => {
                    if std::mem::take(&mut first) {
                        page.note(one.at.start, SAVES);
                    }
                    edits.put(one.at, new);
                }
                None => page.note(one.at.start, HANDS),
                Some(_) => {}
            }
        }
        page.apply(edits)?;
    }
    Ok(())
}

struct Use {
    at: Span,
    new: Option<String>,
}
fn new(said: &str) -> Option<String> {
    let name = said.split(':').next()?;
    let rest = name.strip_prefix(HERO.0)?;
    (rest.is_empty() || rest == WEAPON.1).then(|| format!("{}{}", HERO.1, &said[HERO.0.len()..]))
}
fn table(page: &Page, file: &str) -> Vec<Use> {
    let mut all = vec![];
    if !tells(file) {
        return all;
    }
    every(page, &mut |way: &[&str], at: Span, said: &str| {
        let key = way.last().copied().unwrap_or("");
        let Some(new) = new(said).filter(|_| !OTHER_KEYS.contains(&key)) else { return };
        all.push(Use { at, new: Some(new).filter(|_| FIGURE_KEYS.contains(&key)) });
    });
    for table in page.tables() {
        let own = table.entries.iter().flat_map(|e| {
            let inside = page.text[e.value.clone()].starts_with('{');
            &e.keys[..e.keys.len() - usize::from(!inside)]
        });
        let keys = table.head.iter().chain(own).filter(|k| k.name == HERO.0);
        all.extend(keys.map(|k| Use { at: k.at.clone(), new: None }));
    }
    all
}
fn script(page: &Page) -> Vec<Use> {
    let script = Script::read(&page.text);
    let mut all = vec![];
    for i in 0..script.code.len() {
        let Some((said, new)) = script.code.string(i).and_then(|said| Some((said, new(said)?))) else { continue };
        let clear = said.contains(':')
            || match script.place(i) {
                Place::Compared("name") | Place::Listed("carry") | Place::Called(_, "find", 0) => true,
                Place::Given(key) => FIGURE_KEYS.contains(&key),
                _ => false,
            };
        let other = match script.place(i) {
            Place::Compared(key) | Place::Given(key) | Place::Listed(key) => OTHER_KEYS.contains(&key),
            Place::Called(object, name, _) => matches!(name, "require" | "play") || object == "audio",
            _ => false,
        };
        if clear || !other {
            let at = script.code.all[i].at.clone();
            all.push(Use { at: at.start + 1..at.end - 1, new: Some(new).filter(|_| clear) });
        }
    }
    all
}

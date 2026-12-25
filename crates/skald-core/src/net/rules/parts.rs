use super::{MessageDesc, NetDesc, Rules, things::ThingDesc};
use crate::files;
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use skald_packages::Packages;
use std::collections::{BTreeMap, BTreeSet};

const OF_ENGINE: [(&str, &str); 2] =
    [("match", include_str!("../parts/match.toml")), ("goods", include_str!("../parts/goods.toml"))];

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Part {
    thing: BTreeMap<String, ThingDesc>,
    state: BTreeMap<String, String>,
    message: BTreeMap<String, MessageDesc>,
}

impl Part {
    fn labels(&self) -> impl Iterator<Item = String> + '_ {
        labels(&self.thing, &self.state, &self.message)
    }
}
fn labels<'a>(
    thing: &'a BTreeMap<String, ThingDesc>,
    state: &'a BTreeMap<String, String>,
    message: &'a BTreeMap<String, MessageDesc>,
) -> impl Iterator<Item = String> + 'a {
    let things = thing.keys().map(|k| format!("[thing.{k}]"));
    let states = state.keys().map(|k| format!("[state] {k}"));
    things.chain(states).chain(message.keys().map(|k| format!("[message.{k}]")))
}

pub(super) fn add(desc: &mut NetDesc, packs: &Packages) -> Result<()> {
    let wanted: BTreeSet<String> = std::mem::take(&mut desc.with).into_iter().collect();
    let own: BTreeSet<String> = labels(&desc.thing, &desc.state, &desc.message).collect();
    let mut brought: BTreeMap<String, &str> = BTreeMap::new();
    for name in &wanted {
        let (at, text) = find(name, packs)?;
        let wrong = || format!("error in {at}, which holds only [thing.…], [state] and [message.…]");
        let part: Part = toml::from_str(&text).with_context(wrong)?;
        let alone = NetDesc {
            thing: part.thing.clone(),
            state: part.state.clone(),
            message: part.message.clone(),
            ..NetDesc::default()
        };
        Rules::of(alone).with_context(|| format!("error in {at}"))?;
        for label in part.labels().filter(|l| !own.contains(l)) {
            if let Some(other) = brought.get(&label) {
                bail!(
                    "with: '{other}' and '{name}' both bring {label}. Write {label} into net.toml yourself, or leave \
                     out one of the two"
                );
            }
            brought.insert(label, name);
        }
        part.thing.into_iter().for_each(|(k, v)| {
            desc.thing.entry(k).or_insert(v);
        });
        part.state.into_iter().for_each(|(k, v)| {
            desc.state.entry(k).or_insert(v);
        });
        part.message.into_iter().for_each(|(k, v)| {
            desc.message.entry(k).or_insert(v);
        });
    }
    Ok(())
}
fn find(name: &str, packs: &Packages) -> Result<(String, String)> {
    let rel = format!("net/{name}.toml");
    files::check_name(&rel).context("with")?;
    let own = files::within(&packs.game, &rel)?;
    if in_a_game(packs) && files::exists(&own) {
        return Ok((own.display().to_string(), files::read_to_string(&own)?));
    }
    let mut bring = packs.list.iter().filter(|p| files::exists(p.dir.join(&rel)));
    if let Some(p) = bring.next() {
        if let Some(other) = bring.next() {
            bail!(
                "with: the packages '{}' and '{}' both bring {rel}. Put the one that counts into net/ of the game",
                p.info.name,
                other.info.name
            );
        }
        ensure!(
            p.info.may_use_network(),
            "with: the package '{}' brings {rel} without saying that it uses the network. Write uses = [\"network\"] \
             above [needs] in {}",
            p.info.name,
            p.dir.join("package.toml").display()
        );
        if OF_ENGINE.iter().any(|part| part.0 == name) {
            packs.may_replace("net", name, &p.info.name).context("with")?;
        }
        let at = files::within(&p.dir, &rel)?;
        return Ok((at.display().to_string(), files::read_to_string(&at)?));
    }
    match OF_ENGINE.iter().find(|p| p.0 == name) {
        Some((_, text)) => Ok((rel, text.to_string())),
        None => bail!("with: there is no part '{name}'. Possible: {}", possible(packs).join(", ")),
    }
}
fn in_a_game(packs: &Packages) -> bool {
    !packs.game.as_os_str().is_empty()
}
fn possible(packs: &Packages) -> Vec<String> {
    let mut all: BTreeSet<String> = OF_ENGINE.iter().map(|p| p.0.to_string()).collect();
    if in_a_game(packs) {
        all.extend(packs.list("net", "toml"));
    }
    all.into_iter().collect()
}

#[cfg(test)]
mod tests;

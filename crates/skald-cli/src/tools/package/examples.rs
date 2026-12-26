use super::{
    find::newest,
    source::{Online, Source},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use skald_core::scene::object::closest;
use skald_fetch::LIST_OF_EXAMPLES as LIST;
use skald_packages::{
    Locked, Version,
    choose::is_untested,
    index::{Listed, Published},
    manifest::{NATIVE, skald},
    shared,
    source::Origin,
};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Example {
    pub name: String,
    pub title: String,
    pub about: String,
    pub version: Version,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_not: Option<String>,
}

pub fn online(root: &Path) -> Result<Online> {
    let store = shared().context("there is no place for examples: this computer does not say where your files are")?;
    Online::open(&store, root)
}
pub fn examples(source: &dyn Source, pictures: bool) -> Result<(Vec<Example>, Vec<String>)> {
    let got = source.list(LIST)?;
    let picture = |listed: &Listed| {
        let url = listed.picture.as_ref().filter(|_| pictures)?;
        source.picture(LIST, url).inspect_err(|e| log::warn!("No picture of {}: {e:#}", listed.name)).ok()
    };
    let one = |listed: &Listed| {
        let (published, why_not) = newest(listed)?;
        Some(Example {
            name: listed.name.clone(),
            title: listed.title.clone(),
            about: listed.about.clone(),
            version: published.version,
            picture: picture(listed),
            why_not,
        })
    };
    Ok((got.index.packages.iter().filter_map(one).collect(), got.warnings))
}
pub fn example(source: &dyn Source, name: &str, untested: bool, say: &dyn Fn(&str)) -> Result<PathBuf> {
    let got = source.list(LIST).with_context(|| format!("the example '{name}' cannot be loaded"))?;
    got.warnings.iter().for_each(|w| say(w));
    let all = || got.index.packages.iter().map(|p| p.name.as_str());
    let Some(listed) = got.index.get(name) else {
        let near = closest(name, all()).map(|n| format!(", did you mean '{n}'?")).unwrap_or(".".into());
        bail!("there is no example '{name}'{near} There are: {}", all().collect::<Vec<_>>().join(", "));
    };
    let published = choose(listed, untested)?;
    let locked = Locked {
        name: name.into(),
        version: published.version,
        from: Origin::Registry(LIST.into()),
        tag: None,
        commit: None,
        sum: Some(published.sum.clone()),
    };
    say(&format!("Loading {name} {} …", published.version));
    source.from_list(LIST, &locked, &published.archive)
}
fn choose(listed: &Listed, untested: bool) -> Result<&Published> {
    let name = &listed.name;
    let (published, why) = newest(listed).with_context(|| format!("no version of the example '{name}' is there"))?;
    let Some(why) = why else { return Ok(published) };
    let open = published.blocked.is_none() && published.withdrawn.is_none();
    let may = open && is_untested(published, skald(), NATIVE);
    let how = if may { ". To take it anyway, add --untested" } else { "" };
    ensure!(may && untested, "the example {name} {} does not suit: {why}{how}", published.version);
    Ok(published)
}

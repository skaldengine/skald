use super::shop::Shop;
use anyhow::{Context, Result, anyhow, bail, ensure};
use skald_core::files;
use skald_edit::actions::Args;
use skald_packages::{
    Manifest, NAMES, Package, Version, Wish,
    choose::SKALD,
    source::{Asked, valid_registry},
    straight, valid_name,
};
use std::path::{Component, Path, PathBuf, absolute};

pub struct Wanted {
    pub name: String,
    pub asked: Option<Asked>,
    pub list: Option<String>,
    pub exact: bool,
}

pub fn read(shop: &Shop, what: &str, args: &Args) -> Result<Wanted> {
    if ["https://", "http://", "ssh://", "git@"].iter().any(|s| what.starts_with(s)) {
        return git(what.trim_end_matches('/'), args);
    }
    for option in ["tag", "rev", "name"] {
        ensure!(args.text(option).is_none(), "--{option} belongs to an address such as https://…, '{what}' is none");
    }
    if what.contains(['/', '\\']) || what.starts_with('.') || Path::new(what).is_absolute() {
        return folder(shop, what);
    }
    let (name, version) = what.split_once('@').map_or((what, None), |(name, version)| (name, Some(version)));
    ensure!(valid_name(name), "'{name}' cannot be a package. {NAMES}");
    let bad = |v: &str| format!("'{v}' is not a version, write one to three numbers: {name}@1.2");
    let version = version.map(|v| Wish::of(v).with_context(|| bad(v))).transpose()?;
    let list = args.text("from").filter(|l| *l != SKALD).map(String::from);
    if let Some(list) = &list {
        ensure!(valid_registry(list), "'{list}' cannot be the name of a list, it has only a-z, 0-9 and _");
    }
    let exact = version.is_some();
    let version = match (version, shop.places()?.own(name)) {
        (None, Some(dir)) if list.is_none() => Some(narrow(Package::read(&dir)?.info.version)),
        (version, _) => version,
    };
    let asked = version.map(|version| Asked::Listed { version, from: list.clone() });
    Ok(Wanted { name: name.into(), asked, list, exact })
}
pub fn narrow(version: Version) -> Wish {
    let [a, b, _] = version.0;
    Wish::of(&format!("{a}.{b}")).expect("two numbers are a wish")
}
fn git(address: &str, args: &Args) -> Result<Wanted> {
    let mut table = toml::Table::from_iter([("git".to_string(), toml::Value::from(address))]);
    table.extend(["tag", "rev"].iter().filter_map(|k| Some((k.to_string(), toml::Value::from(args.text(k)?)))));
    ensure!(
        table.len() == 2,
        "say which state of {address} you want, a tag or a commit: --tag v0.4.0, or --rev 4be1c07f"
    );
    let asked = Asked::try_from(toml::Value::Table(table)).map_err(|e| anyhow!("{e}"))?;
    let name = args.text("name").map_or_else(|| guess(address), String::from);
    ensure!(valid_name(&name), "say what the package is called: --name NAME. '{name}' is not possible. {NAMES}");
    Ok(Wanted { name, asked: Some(asked), list: None, exact: true })
}
fn guess(address: &str) -> String {
    let last = address.rsplit(['/', ':']).next().unwrap_or_default();
    let name = last.strip_suffix(".git").unwrap_or(last).to_ascii_lowercase().replace('-', "_");
    name.strip_prefix("skald_").filter(|n| valid_name(n)).map(String::from).unwrap_or(name)
}
fn folder(shop: &Shop, what: &str) -> Result<Wanted> {
    let places = shop.places()?;
    let whole = |p: &Path| -> Result<PathBuf> { Ok(straight(&absolute(p)?)) };
    let dir = whole(&shop.at.join(what))?;
    let file = dir.join("package.toml");
    if !file.is_file() {
        bail!("there is no package in {}, a package has a package.toml", dir.display());
    }
    let info =
        Manifest::parse(&files::read_to_string(&file)?).with_context(|| format!("error in {}", file.display()))?;
    let mut homes = places.homes().into_iter().filter_map(|h| whole(&h).ok());
    let asked = if homes.any(|h| dir.parent() == Some(h.as_path())) {
        Asked::Listed { version: narrow(info.version), from: None }
    } else {
        Asked::Folder(way(&whole(&places.game)?, &dir))
    };
    let exact = matches!(asked, Asked::Folder(_));
    Ok(Wanted { name: info.name, asked: Some(asked), list: None, exact })
}
fn way(from: &Path, to: &Path) -> String {
    let (a, b): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let same = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let up = a[same..].iter().map(|_| Component::ParentDir);
    let way: PathBuf = if same == 0 { to.into() } else { up.chain(b[same..].iter().copied()).collect() };
    way.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_says_the_name() {
        for (address, name) in [
            ("https://github.com/mira/lanterns", "lanterns"),
            ("https://github.com/mira/skald-street-lamps.git", "street_lamps"),
            ("git@github.com:mira/Fog.git", "fog"),
            ("git@host:fog", "fog"),
        ] {
            assert_eq!(guess(address), name);
        }
    }
    #[test]
    fn a_folder_is_named_from_the_game() {
        let from = Path::new("/work/games/village");
        assert_eq!(way(from, Path::new("/work/shared/tools")), "../../shared/tools");
        assert_eq!(way(from, Path::new("/work/games/village/own/tools")), "own/tools");
    }
}

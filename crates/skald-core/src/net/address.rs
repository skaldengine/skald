use super::{Net, PORT};
use crate::files::{self, Workspace};
use anyhow::{Context, Result};
use skald_net::{
    door::{Pack, number},
    secret::{Key, unspell_key},
};
use skald_packages::{Package, Packages};
use std::{
    net::{SocketAddr, ToSocketAddrs},
    path::Path,
};

const ASIDE: [&str; 12] = [
    "assets.toml",
    "bots",
    "docs",
    "example",
    "packages",
    "texts",
    "check.luau",
    "folders.toml",
    "imports.toml",
    "package.toml",
    "pictures.toml",
    "settings.toml",
];

pub fn version(game: &Path, own: &str, brought: &[Pack]) -> u64 {
    version_with(env!("CARGO_PKG_VERSION"), game, own, brought)
}
fn version_with(engine: &str, game: &Path, own: &str, brought: &[Pack]) -> u64 {
    let begin = number(&format!("{own} {engine}"));
    let sum = brought.iter().fold(files_of(game, begin, ""), |sum, p| sum.rotate_left(7) ^ number(&p.mark()));
    sum.max(1)
}
pub fn brought(packs: &Packages) -> Vec<Pack> {
    let one = |p: &Package| {
        let sums = [files_of(&p.dir, 1, "scenes"), files_of(&p.dir.join("scenes"), 0, "")];
        Pack::new(&p.info.name, &p.info.version.to_string(), sums)
    };
    let mut all: Vec<Pack> = packs.list.iter().map(one).collect();
    all.sort_by(|a, b| a.name().cmp(b.name()));
    all
}
fn files_of(dir: &Path, begin: u64, without: &str) -> u64 {
    let mut all = files::walk(dir);
    all.retain(|p| {
        let end = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        let part = p.strip_prefix(dir).ok().and_then(|p| p.components().next());
        let part = part.map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        matches!(end, "toml" | "luau") && Workspace::is_source(dir, p) && !ASIDE.contains(&&part[..]) && part != without
    });
    all.sort();
    let mut sum = begin;
    for p in all {
        let name = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        let text = files::read_to_string(&p).unwrap_or_default().replace('\r', "");
        sum = sum.rotate_left(7) ^ number(&name) ^ number(&text).rotate_left(23);
    }
    sum
}
impl Net {
    pub(super) fn know_version(&mut self) {
        if self.version == 0 {
            self.brought = brought(&self.packs);
            self.version = version(&self.dir, &self.rules.desc.version, &self.brought);
        }
    }
}
pub fn address(t: &str) -> Result<(SocketAddr, Option<Key>)> {
    let t = t.trim();
    let (at, key) = t.split_once('#').map_or((t, None), |(a, k)| (a, Some(k)));
    let key = key.map(|k| unspell_key(k).context("the key of this invitation is damaged")).transpose()?;
    let full = if at.parse::<std::net::Ipv6Addr>().is_ok() {
        format!("[{at}]:{}", PORT)
    } else if at.rsplit_once(':').is_some_and(|(_, p)| p.parse::<u16>().is_ok()) {
        at.to_string()
    } else {
        format!("{at}:{}", PORT)
    };
    let mut all = full.to_socket_addrs().with_context(|| format!("'{at}' is not an address that can be found"))?;
    let v4 = all.find(SocketAddr::is_ipv4).with_context(|| format!("'{at}' has no IPv4 address"))?;
    Ok((v4, key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_net::secret::spell;
    #[test]
    fn addresses_are_understood() {
        let at = |t: &str| address(t).map(|a| (a.0.to_string(), a.1.is_some())).unwrap_or_default();
        assert_eq!(at("127.0.0.1"), ("127.0.0.1:7461".into(), false));
        assert_eq!(at(" 10.0.0.2:99 "), ("10.0.0.2:99".into(), false));
        assert_eq!(at(&format!("10.0.0.2:99#{}", spell(&[7; 32]))), ("10.0.0.2:99".into(), true));
        assert!(address("10.0.0.2:99#abc").is_err());
    }
    #[test]
    fn a_package_counts_with_what_changes_the_game() {
        let home = std::env::temp_dir().join(format!("skald-net-same-{}", std::process::id()));
        std::fs::remove_dir_all(&home).ok();
        let put = |path: &str, text: &str| {
            let path = home.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let look = || {
            let wanted = toml::from_str("lamps = \"1\"").unwrap();
            brought(&Packages::load(&home, &home.join("game"), &wanted).unwrap())
        };
        let game = || version(&home.join("game"), "", &look());
        put("game/game.toml", "");
        put("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n");
        put("packages/lamps/scripts/init.luau", "return {}\n");
        let (first, all) = (look(), game());
        for file in [
            "texts/en.toml",
            "docs/lamps.md",
            "docs/a.toml",
            "example/facts.toml",
            "models/lamp.glb",
            "check.luau",
            ".git/a.toml",
        ] {
            put(&format!("packages/lamps/{file}"), "a = 1");
        }
        put("packages/lamps/scripts/init.luau", "return {}\r\n");
        put("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\nabout = \"Light\"\n");
        put("game/packages/other/scripts/init.luau", "return 1");
        assert_eq!((look(), game()), (first.clone(), all));

        let mut seen = vec![first];
        for file in ["scenes/a.toml", "scripts/a.luau", "net/lamps.toml", "components/a.luau", "lamps/hall.toml"] {
            put(&format!("packages/lamps/{file}"), "a = 1");
            assert!(!seen.contains(&look()), "{file}");
            assert_eq!(game() == all, file == "scenes/a.toml", "{file}");
            seen.push(look());
        }
        put("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.1.0\"\n");
        assert!(!seen.contains(&look()));
        std::fs::remove_dir_all(home).ok();
    }
    #[test]
    fn the_same_files_on_another_engine_are_another_version() {
        let home = std::env::temp_dir().join(format!("skald-net-engine-{}", std::process::id()));
        std::fs::remove_dir_all(&home).ok();
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("game.toml"), "").unwrap();
        let on = |engine: &str| version_with(engine, &home, "", &[]);
        assert_ne!(on("0.3.0"), on("0.3.1"));
        assert_eq!(on(env!("CARGO_PKG_VERSION")), version(&home, "", &[]));
        std::fs::remove_dir_all(home).ok();
    }
}

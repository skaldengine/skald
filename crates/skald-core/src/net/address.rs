//! Woran sich gleiche Spiele erkennen, und was jemand eintippt, um eines zu finden.
use super::PORT;
use crate::files;
use anyhow::{Context, Result};
use skald_net::{
    door::number,
    secret::{Key, unspell_key},
};
use std::{
    net::{SocketAddr, ToSocketAddrs},
    path::Path,
};

/// Fingerabdruck aller Textdateien des Spiels. Zwei Seiten mit verschiedenen Dateien sähen verschiedene Spiele
pub fn version(game: &Path, own: &str) -> u64 {
    let mut all = files::walk(game);
    all.retain(|p| {
        let end = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        let part = p.strip_prefix(game).ok().and_then(|p| p.components().next());
        let part = part.map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        let is_types = p.to_string_lossy().ends_with(".d.luau");
        !is_types
            && matches!(end, "toml" | "luau")
            && !["bots", "texts", "pictures.toml", "settings.toml", "imports.toml"].contains(&&part[..])
    });
    all.sort();
    let mut sum = number(&format!("{own} {}", env!("CARGO_PKG_VERSION")));
    for p in all {
        let name = p.strip_prefix(game).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        // Zeilenenden dürfen verschieden sein
        let text = files::read_to_string(&p).unwrap_or_default().replace('\r', "");
        sum = sum.rotate_left(7) ^ number(&name) ^ number(&text).rotate_left(23);
    }
    sum.max(1)
}
/// Adresse aus dem, was jemand eintippt: `name`, `name:port` oder eine Einladung `name:port#schlüssel`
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
    // Der Anschluss spricht IPv4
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
}

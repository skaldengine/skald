//! Spiele finden, und was ein offenes Spiel über sich sagt.
use super::{Net, open::local_only, port};
use anyhow::{Result, bail};
use skald_net::{
    directory::{self, Listing},
    door::{Host, Info, number},
    lan::Finder,
    relay::Code,
    secret::Key,
};
use std::net::{SocketAddr, ToSocketAddrs};

/// Was sich an einem offenen Spiel ändern lässt, `None`: bleibt
#[derive(Default)]
pub struct News {
    pub name: Option<String>,
    pub tags: Option<String>,
    /// Suchenden antworten
    pub open: Option<bool>,
    /// Im Verzeichnis stehen
    pub public: Option<bool>,
}
/// Spiele, die gerade zu finden sind
#[derive(Default)]
pub struct Lobby {
    pub finder: Option<Finder>,
    /// Die Liste hat sich geändert
    pub news: bool,
    /// Vermittler, wenn es ein anderer ist als der aus `net.toml`, so wie ihn jemand schrieb
    pub(super) relay: Option<String>,
    /// Code des Raums und Fehler, die das Skript schon kennt
    pub(super) room: (Option<Code>, Option<&'static str>),
    /// Was dieses Spiel über sich sagen würde, wenn es zu finden wäre
    pub(super) shut: Option<Info>,
}
impl Net {
    /// Nach Spielen im eigenen Netz suchen, `false` hört auf
    pub fn find(&mut self, on: bool) -> Result<()> {
        self.lobby.finder = match on {
            true => Some(Finder::over(port::any(local_only())?, number(&self.game), local_only())),
            false => None,
        };
        let d = self.directory();
        self.lobby.finder.iter_mut().for_each(|f| f.directory = d);
        Ok(())
    }
    /// Dieses Spiel in einem anderen Verzeichnis eintragen als dem aus `net.toml`
    pub fn list_at(&mut self, at: SocketAddr) {
        if let Some(d) = self.door() {
            d.listing = Some(Listing::new(at));
        }
    }
    pub(super) fn about(&self, name: String, locked: bool, key: Key) -> Info {
        let (scene, most) = (self.scene.clone(), self.rules.desc.players as u8);
        Info { name, scene, players: 0, most, locked, key, version: self.version, tags: String::new() }
    }
    /// Was andere beim Suchen über dieses Spiel erfahren, auch während es läuft. `None`: wie bisher
    pub fn describe(&mut self, n: News) -> Result<()> {
        let News { name, tags, open, public } = n;
        let mut shut = self.lobby.shut.take();
        let (was, list) = (shut.is_none(), self.directory());
        let Some(d) = self.door() else { bail!("net.describe: this game is not hosting, call net.host() first") };
        if let Some(mut i) = d.info.take().or(shut.take()) {
            name.into_iter().for_each(|n| i.name = n);
            tags.into_iter().for_each(|t| i.tags = t);
            if open.unwrap_or(was) { d.info = Some(i) } else { shut = Some(i) }
        }
        match public {
            Some(true) if d.listing.is_none() => d.listing = list.map(Listing::new),
            Some(false) => d.listing = None,
            _ => {}
        }
        self.lobby.shut = shut;
        Ok(())
    }
    /// Wer ausgesperrt war, darf wieder herein
    pub fn pardon(&mut self) {
        self.door().into_iter().for_each(Host::pardon);
        self.unbar_all();
    }
    /// Adresse des Verzeichnisses aus `net.toml`
    pub(super) fn directory(&self) -> Option<SocketAddr> {
        let d = self.rules.desc.directory.trim();
        if d.is_empty() || local_only() {
            return None;
        }
        let full = if d.contains(':') { d.to_string() } else { format!("{d}:{}", directory::PORT) };
        full.to_socket_addrs().ok()?.find(SocketAddr::is_ipv4)
    }
    pub(super) fn look(&mut self) {
        if let Some(f) = &mut self.lobby.finder {
            self.lobby.news |= f.pump(self.now);
        }
        self.watch_room();
    }
}

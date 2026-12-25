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

#[derive(Default)]
pub struct News {
    pub name: Option<String>,
    pub tags: Option<String>,
    pub open: Option<bool>,
    pub public: Option<bool>,
}
#[derive(Default)]
pub struct Lobby {
    pub finder: Option<Finder>,
    pub news: bool,
    pub(super) relay: Option<String>,
    pub(super) room: (Option<Code>, Option<&'static str>),
    pub(super) shut: Option<Info>,
}
impl Net {
    pub fn find(&mut self, on: bool) -> Result<()> {
        self.lobby.finder = match on {
            true => Some(Finder::over(port::any(local_only())?, number(&self.game), local_only())),
            false => None,
        };
        let d = self.directory();
        self.lobby.finder.iter_mut().for_each(|f| f.directory = d);
        Ok(())
    }
    pub fn list_at(&mut self, at: SocketAddr) {
        if let Some(d) = self.door() {
            d.listing = Some(Listing::new(at));
        }
    }
    pub(super) fn about(&self, name: String, locked: bool, key: Key) -> Info {
        let (scene, most) = (self.scene.clone(), self.rules.desc.players as u8);
        Info { name, scene, players: 0, most, locked, key, version: self.version, tags: String::new() }
    }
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
    pub fn pardon(&mut self) {
        self.door().into_iter().for_each(Host::pardon);
        self.unbar_all();
    }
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

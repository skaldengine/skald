//! Ein Spiel öffnen, einem beitreten, Spiele in der Nähe finden.
use super::{
    Deed, Follow, Net, Player, Role, Serve, Watch,
    address::{address, version},
    mates::MATES,
    roll::Way,
    serve::grace,
};
use anyhow::{Context, Result, bail};
use skald_net::{
    directory::{self, Listing},
    door::{Guest, Host, Info, Rules as House, Wish, number, password},
    lan::Finder,
    line::{Line, Udp},
    secret::{Key, Pair, spell},
};
use std::net::{SocketAddr, ToSocketAddrs};

pub struct HostOpts {
    pub name: String,
    /// Was das Spiel Suchenden über sich sagt
    pub tags: String,
    pub password: String,
    pub port: Option<u16>,
    pub players: Option<usize>,
    /// Nur, wer eine Karte mit diesem Stempel hat
    pub tokens: Option<Key>,
    /// Nur dieser Computer
    pub local: bool,
    /// Spielt hier auch jemand? Sein Name
    pub player: Option<String>,
    /// Statt eines echten Anschlusses
    pub line: Option<Box<dyn Line>>,
    /// Suchenden antworten
    pub open: bool,
    /// Ins Verzeichnis eintragen
    pub public: bool,
}
impl Default for HostOpts {
    fn default() -> Self {
        Self {
            name: String::new(),
            tags: String::new(),
            password: String::new(),
            port: None,
            players: None,
            tokens: None,
            local: local_only(),
            player: Some(String::new()),
            line: None,
            open: true,
            public: false,
        }
    }
}
#[derive(Default)]
pub struct JoinOpts {
    pub name: String,
    pub password: String,
    pub token: String,
    /// Nur zusehen
    pub watch: bool,
    /// Nicht weitermachen, wenn der Server geht
    pub declines: bool,
    pub line: Option<Box<dyn Line>>,
}
/// Tests und Prüfungen sprechen nur mit diesem Computer
fn local_only() -> bool {
    std::env::var("SKALD_NET").is_ok_and(|v| v == "local")
}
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
    /// Was dieses Spiel über sich sagen würde, wenn es zu finden wäre
    pub(super) shut: Option<Info>,
}
impl Net {
    /// Aus dem laufenden Spiel wird ein Server
    pub fn host(&mut self, o: HostOpts) -> Result<()> {
        if self.is_busy() {
            bail!("net.host: this game already has a connection, call net.leave() first");
        }
        if self.version == 0 {
            self.version = version(&self.dir, &self.rules.desc.version);
        }
        let line: Box<dyn Line> = match o.line {
            Some(l) => l,
            None => {
                let port = o.port.unwrap_or(self.rules.desc.port);
                // Sieben Spiele an einem Computer finden Platz
                let mut open = (port..port.saturating_add(8)).map(|p| Udp::open(p, o.local));
                let first = open.next().context("no port")?;
                let u = first.or_else(|e| if o.port.is_some() { Err(e) } else { open.find_map(Result::ok).ok_or(e) });
                Box::new(u.with_context(|| format!("UDP port {port} cannot be opened, another program uses it"))?)
            }
        };
        let pair = Pair::new();
        let name = if o.name.is_empty() { self.game.clone() } else { o.name };
        let most = self.rules.desc.players;
        // Wer hier schon spielt, behält seinen Platz
        let me = self.me.filter(|_| o.player.is_some()).unwrap_or(0);
        let players = o.players.unwrap_or(most).max(me + 1).min(most);
        let info = Info {
            tags: o.tags,
            players: o.player.is_some() as u8,
            most: players as u8,
            ..self.about(name, !o.password.is_empty(), pair.public)
        };
        let mut door = Host::new(House {
            game: number(&self.game),
            version: self.version,
            players,
            watchers: most..self.rules.seats(),
            per_address: self.rules.desc.per_address,
            password: password(&o.password),
            tokens: o.tokens,
            rate: self.rules.desc.budget as f64 * 1200.0,
            grace: grace(self.rules.desc.grace),
            pair,
        });
        self.lobby.shut = (!o.open).then(|| info.clone());
        door.info = o.open.then_some(info);
        door.listing = self.directory().filter(|_| o.public).map(Listing::new);
        if self.rules.roll() {
            self.host_round(door, line, o.player);
            return Ok(());
        }
        match o.player {
            Some(n) => {
                let n = if n.is_empty() { self.name() } else { n };
                self.me = door.sit_at(me, &n, false).then_some(me);
                self.players[me].iter_mut().for_each(|p| p.name = n.clone());
            }
            None => {
                // Hier spielt niemand
                (1..=MATES).for_each(|n| self.person_leaves(n));
                let old = self.me.take().unwrap_or(0);
                self.parted.extend(self.players[old].take().map(|p| (old, p)));
                self.deeds.retain(|d| !matches!(d, Deed::Join(k) if *k == old));
            }
        }
        // Wer vom Skript gelenkt wird oder neben dem ersten sitzt, behält seinen Platz, wenn es ihn noch gibt
        let here = self.locals();
        for (k, p) in self.players.iter_mut().enumerate() {
            let sits = |p: &Player| p.bot || (Some(k) != self.me && here.iter().any(|l| l.0 == k));
            if let Some(p) = p.take_if(|p| sits(p) && !door.sit_at(k, &p.name, p.bot)) {
                self.mates.list.retain(|_, m| m.seat != Some(k));
                self.deeds.push(Deed::Leave(k, "made room".into(), p.serial));
                self.parted.push((k, p));
            }
        }
        self.role = Role::Serve(Box::new(Serve::new(door, line)));
        self.awake = true;
        Ok(())
    }
    /// Gibt es eine Verbindung, auch eine, die erst entsteht?
    pub fn is_busy(&self) -> bool {
        match &self.role {
            Role::Alone => false,
            Role::Roll(r) => !matches!(r.way, Way::Alone),
            _ => true,
        }
    }
    fn name(&self) -> String {
        self.me.and_then(|k| self.players[k].as_ref()).map_or("Player".into(), |p| p.name.clone())
    }
    /// Einem Spiel beitreten. Bis der Server antwortet, geht es hier weiter wie bisher
    pub fn join(&mut self, to: &str, o: JoinOpts) -> Result<()> {
        if self.is_busy() {
            bail!("net.join: this game already has a connection, call net.leave() first");
        }
        if self.version == 0 {
            self.version = version(&self.dir, &self.rules.desc.version);
        }
        let (to, key) = address(to)?;
        let line: Box<dyn Line> = match o.line {
            Some(l) => l,
            None => Box::new(Udp::open(0, to.ip().is_loopback()).context("no UDP port can be opened")?),
        };
        let name = if o.name.is_empty() { self.name() } else { o.name };
        let wish = Wish {
            to,
            key,
            password: password(&o.password),
            game: number(&self.game),
            version: self.version,
            name,
            token: o.token,
            rate: 64_000.0,
            grace: grace(self.rules.desc.grace),
            meet: self.directory(),
            watch: o.watch,
            known: self.memory.all(),
            heir: None,
        };
        let door = Guest::new(wish, self.now);
        if let Role::Roll(r) = &mut self.role {
            r.name = door.wish.name.clone();
            r.open(Way::Guest(Box::new(door)), line);
        } else {
            let mut f = Follow::new(door, line, &self.rules);
            f.declines = o.declines;
            self.role = Role::Follow(Box::new(f));
        }
        self.awake = true;
        Ok(())
    }
    /// Text für einen Freund: Adresse und Schlüssel dieses Spiels
    pub fn invite(&mut self) -> Option<String> {
        let (port, key) = match &mut self.role {
            Role::Serve(s) => (s.line.port(), s.door.rules.pair.public),
            Role::Roll(r) => (r.port(), r.host()?.rules.pair.public),
            _ => return None,
        };
        let at = Udp::own_ip().map_or("127.0.0.1".to_string(), |i| i.to_string());
        Some(format!("{at}:{}#{}", port.unwrap_or(super::PORT), spell(&key)))
    }
    /// Nach Spielen im eigenen Netz suchen, `false` hört auf
    pub fn find(&mut self, on: bool) -> Result<()> {
        self.lobby.finder = match on {
            true => Some(Finder::new(number(&self.game), local_only())?),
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
    /// Die Tür dieses Spiels, wenn es Gäste hereinlässt
    pub(super) fn door(&mut self) -> Option<&mut Host> {
        match &mut self.role {
            Role::Serve(s) => Some(&mut s.door),
            Role::Roll(r) => r.host(),
            _ => None,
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
    }
    /// Adresse des Verzeichnisses aus `net.toml`
    fn directory(&self) -> Option<SocketAddr> {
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
    }
    /// Ist die Leitung gerechnet, gibt es keine Uhr
    pub fn is_simulated(&self) -> bool {
        matches!(self.watch, Watch::Set)
    }
}

use super::{
    Deed, Follow, Net, Player, Role, Serve, Watch,
    address::{address, version},
    mates::MATES,
    roll::Way,
    serve::grace,
};
use anyhow::{Context, Result, bail};
use skald_net::{
    directory::Listing,
    door::{Guest, Host, Info, Rules as House, Wish, number, password},
    line::{Line, Udp},
    relay::{Bridge, HOST},
    secret::{Key, Pair, spell},
};

pub struct HostOpts {
    pub name: String,
    pub tags: String,
    pub password: String,
    pub port: Option<u16>,
    pub players: Option<usize>,
    pub tokens: Option<Key>,
    pub local: bool,
    pub player: Option<String>,
    pub line: Option<Box<dyn Line>>,
    pub open: bool,
    pub public: bool,
    pub room: bool,
    pub relay: Option<String>,
    pub direct: Option<bool>,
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
            room: false,
            relay: None,
            direct: None,
        }
    }
}
#[derive(Default)]
pub struct JoinOpts {
    pub name: String,
    pub password: String,
    pub token: String,
    pub watch: bool,
    pub declines: bool,
    pub relay: Option<String>,
    pub direct: Option<bool>,
    pub line: Option<Box<dyn Line>>,
}
pub(super) fn local_only() -> bool {
    std::env::var("SKALD_NET").is_ok_and(|v| v == "local")
}
impl Net {
    pub fn host(&mut self, o: HostOpts) -> Result<()> {
        if self.is_busy() {
            bail!("net.host: this game already has a connection, call net.leave() first");
        }
        if self.version == 0 {
            self.version = version(&self.dir, &self.rules.desc.version);
        }
        let relay = if o.room { Some(self.relay_for(o.relay, o.local)?) } else { None };
        let line: Box<dyn Line> = match o.line {
            Some(l) => l,
            None => {
                let port = o.port.unwrap_or(self.rules.desc.port);
                let mut open = (port..port.saturating_add(8)).map(|p| Udp::open(p, o.local));
                let first = open.next().context("no port")?;
                let u = first.or_else(|e| if o.port.is_some() { Err(e) } else { open.find_map(Result::ok).ok_or(e) });
                Box::new(u.with_context(|| format!("UDP port {port} cannot be opened, another program uses it"))?)
            }
        };
        let direct = o.direct.unwrap_or(self.rules.desc.direct);
        let line: Box<dyn Line> = match (relay, self.lasting.as_ref().and_then(|l| l.room)) {
            (Some(at), Some(code)) => Box::new(Bridge::open_as(line, at, code, direct)),
            (Some(at), None) => Box::new(Bridge::open(line, at, direct)),
            (None, _) => line,
        };
        let pair = self.lasting.as_ref().map_or_else(Pair::new, |l| l.pair.clone());
        let name = if o.name.is_empty() { self.game.clone() } else { o.name };
        let most = self.rules.desc.players;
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
                (1..=MATES).for_each(|n| self.person_leaves(n));
                self.vacate();
            }
        }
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
        self.greet_all();
        Ok(())
    }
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
    pub fn join(&mut self, to: &str, o: JoinOpts) -> Result<()> {
        if self.is_busy() {
            bail!("net.join: this game already has a connection, call net.leave() first");
        }
        if self.version == 0 {
            self.version = version(&self.dir, &self.rules.desc.version);
        }
        let room = self.room_of(to, o.relay)?;
        let (to, key) = if room.is_some() { (HOST, None) } else { address(to)? };
        let first = room.map_or(to, |r| r.1);
        let line: Box<dyn Line> = match o.line {
            Some(l) => l,
            None => Box::new(Udp::open(0, first.ip().is_loopback()).context("no UDP port can be opened")?),
        };
        let direct = o.direct.unwrap_or(self.rules.desc.direct);
        let (line, inside): (Box<dyn Line>, _) = match room {
            Some((code, at)) => {
                let b = Bridge::enter(line, at, code, direct);
                let key = b.key();
                (Box::new(b), Some(key))
            }
            None => (line, None),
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
            meet: self.directory().filter(|_| inside.is_none()),
            watch: o.watch,
            known: self.memory.all(),
            heir: None,
            own: Some(self.memory.own()),
            room: inside,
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
    pub fn invite(&mut self) -> Option<String> {
        if self.door().is_some()
            && let Some(code) = self.room_code()
        {
            return Some(code);
        }
        let (port, key) = match &mut self.role {
            Role::Serve(s) => (s.line.port(), s.door.rules.pair.public),
            Role::Roll(r) => (r.port(), r.host()?.rules.pair.public),
            _ => return None,
        };
        let at = Udp::own_ip().map_or("127.0.0.1".to_string(), |i| i.to_string());
        Some(format!("{at}:{}#{}", port.unwrap_or(super::PORT), spell(&key)))
    }
    pub(super) fn door(&mut self) -> Option<&mut Host> {
        match &mut self.role {
            Role::Serve(s) => Some(&mut s.door),
            Role::Roll(r) => r.host(),
            _ => None,
        }
    }
    pub fn is_simulated(&self) -> bool {
        matches!(self.watch, Watch::Set)
    }
}

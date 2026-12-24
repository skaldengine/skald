//! Spiele öffnen, finden und ihnen beitreten.
use super::{
    super::{
        R,
        access::{table_or, with},
        error::{bad, err},
    },
    NetU, net,
};
use crate::net::{Halt, HostOpts, JoinOpts, Net, News};
use mlua::{Lua, Table, UserDataMethods};
use serde::Deserialize;
use skald_net::secret::spell;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Hosting {
    name: String,
    /// Freier Text für alle, die suchen
    tags: String,
    password: String,
    port: Option<u16>,
    players: Option<usize>,
    /// Ins Verzeichnis eintragen
    public: bool,
    /// Nicht einmal im eigenen Netz zu finden
    hidden: bool,
    /// Einen Raum mit einem Code öffnen
    room: bool,
    /// Vermittler dafür, sonst der aus `net.toml`
    relay: Option<String>,
    /// `false`: Die anderen erfahren die eigene Adresse nicht
    direct: Option<bool>,
    /// Name des Spielers hier
    player: String,
    /// Die Welt bleibt, unter diesem Namen
    world: Option<String>,
}
/// Was sich daran im Spiel noch ändern lässt
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Described {
    name: Option<String>,
    tags: Option<String>,
    hidden: Option<bool>,
    public: Option<bool>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Joining {
    password: String,
    token: String,
    player: String,
    /// Nur zusehen
    watch: bool,
    /// Weitermachen, wenn der Server geht. Ohne Angabe: ja, wenn das Spiel es vorsieht
    take_over: Option<bool>,
    /// Wie beim Öffnen
    relay: Option<String>,
    direct: Option<bool>,
}
pub(super) fn methods<M: UserDataMethods<NetU>>(m: &mut M) {
    m.add_method("host", |lua, _, t: Option<Table>| {
        let h: Hosting = table_or(lua, t)?;
        let o = HostOpts {
            name: h.name,
            tags: h.tags,
            password: h.password,
            port: h.port,
            players: h.players,
            player: Some(h.player),
            open: !h.hidden,
            public: h.public,
            room: h.room,
            relay: h.relay,
            direct: h.direct,
            world: h.world,
            ..Default::default()
        };
        net(lua, |n| {
            if n.replaying {
                return Ok(());
            }
            n.host(o).map_err(err)?;
            with(lua, |w| n.begin_world(w))
        })
    });
    m.add_method("join", |lua, _, (to, t): (String, Option<Table>)| {
        let j: Joining = table_or(lua, t)?;
        let declines = j.take_over == Some(false);
        let (name, watch) = (j.player, j.watch);
        let (relay, direct) = (j.relay, j.direct);
        let o = JoinOpts { name, password: j.password, token: j.token, watch, declines, relay, direct, line: None };
        net(lua, |n| if n.replaying { Ok(()) } else { n.join(&to, o).map_err(err) })
    });
    m.add_method("describe", |lua, _, t: Option<Table>| {
        let d: Described = table_or(lua, t)?;
        let news = News { name: d.name, tags: d.tags, open: d.hidden.map(|h| !h), public: d.public };
        net(lua, |n| n.describe(news).map_err(err))
    });
    m.add_method("leave", |lua, _, ()| {
        net(lua, |n| {
            if n.lasting.is_some() {
                // Erst am Ende dieses Schrittes, dann ist alles gesichert
                n.halt = Some(Halt::Stop);
            } else if !n.replaying {
                n.leave();
            }
            Ok(())
        })
    });
    m.add_method("invite", |lua, _, ()| {
        net(lua, |n| match n.invite() {
            Some(t) => Ok(t),
            None => bad("net.invite: this game is not hosting, call net.host() first"),
        })
    });
    m.add_method("find", |lua, _, on: bool| net(lua, |n| n.find(on).map_err(err)));
}
/// Liste für `net.find`, das nächste zuerst
pub(super) fn games(lua: &Lua, n: &Net) -> R<Table> {
    let all = lua.create_table()?;
    let mut list: Vec<_> = n.lobby.finder.iter().flat_map(|f| &f.games).collect();
    list.sort_by(|a, b| a.1.ping.unwrap_or(9999.0).total_cmp(&b.1.ping.unwrap_or(9999.0)));
    for (at, g) in list {
        let t = lua.create_table()?;
        t.set("name", &g.info.name[..])?;
        t.set("scene", &g.info.scene[..])?;
        t.set("tags", &g.info.tags[..])?;
        t.set("ping", g.ping)?;
        t.set("players", g.info.players)?;
        t.set("most", g.info.most)?;
        t.set("locked", g.info.locked)?;
        // Mit dem Schlüssel: Wer sich dazwischensetzt, fällt auf
        t.set("address", format!("{at}#{}", spell(&g.info.key)))?;
        t.set("fits", g.info.version == n.version || n.version == 0)?;
        all.push(t)?;
    }
    Ok(all)
}

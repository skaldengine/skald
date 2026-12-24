//! Dinge mit `sight` in net.toml: wer erfährt, wo sie sind, und wer es trotzdem erfahren soll.
use super::{
    super::{R, access::with, entity::Ent, error::bad},
    NetU, net,
    player::{PlayerU, who},
    seat,
};
use mlua::{UserDataMethods, Value};

pub(super) fn methods<M: UserDataMethods<NetU>>(m: &mut M) {
    // Wem etwas verborgen ist, der erfährt eine Weile trotzdem, wo es ist: dieser Spieler, oder alle in der Nähe
    m.add_method("reveal", |lua, _, (e, secs, whom): (Ent, f64, Value)| {
        let (whom, near) = match &whom {
            Value::Nil => (None, f32::INFINITY),
            Value::Integer(m) => (None, *m as f32),
            Value::Number(m) => (None, *m as f32),
            Value::UserData(u) if u.is::<PlayerU>() => (Some(*u.borrow::<PlayerU>()?), f32::INFINITY),
            v => return bad(format!("net.reveal: expected metres or a player, got {}", v.type_name())),
        };
        net(lua, |n| match whom {
            // Auf dem Platz dessen, der ging, sitzt vielleicht schon jemand anders
            Some(p) if !p.stays(n) => Ok(()),
            _ => with(lua, |w| n.reveal(w, e.0, secs, whom.map(|p| p.seat), near)),
        })
    });
    m.add_method("known_to", |lua, _, e: Ent| {
        let all: Vec<_> = net(lua, |n| Ok(n.known_to(e.0).into_iter().filter_map(|k| seat(n, k)).collect()))?;
        all.into_iter().map(|(k, s)| who(lua, k, s)).collect::<R<Vec<_>>>()
    });
    m.add_method("knows_of", |lua, _, (p, e): (PlayerU, Ent)| net(lua, |n| Ok(p.stays(n) && n.knows(p.seat, e.0))));
    m.add_method("see", |lua, _, metres: Option<f32>| {
        if metres.is_some_and(|m| m.is_nan() || m < 5.0) {
            return bad("net.see: at least 5 m, or nil for as far as the view reaches");
        }
        net(lua, |n| match n.leads() {
            true => {
                n.see(metres);
                Ok(())
            }
            false => bad("net.see: only the server decides how far somebody sees"),
        })
    });
}

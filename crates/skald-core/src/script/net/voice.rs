//! Miteinander reden, aus Sicht des Skripts.
use super::{
    super::{R, access::with, error::bad},
    NetU, net,
    player::PlayerU,
};
use crate::net::{Net, To};
use mlua::{Lua, UserDataFields, UserDataMethods};

fn ask(n: &Net) -> R<()> {
    match n.rules.desc.voice {
        Some(_) => Ok(()),
        None => bad("there is no [voice] in net.toml. An empty one is enough for players to talk"),
    }
}
pub(super) fn fields<F: UserDataFields<NetU>>(f: &mut F) {
    f.add_field_method_get("can_talk", |lua, _| {
        let some = net(lua, |n| Ok(n.rules.desc.voice.is_some()))?;
        with(lua, |w| some && w.others.calls.able)
    });
    f.add_field_method_get("recording", |lua, _| with(lua, |w| w.others.calls.records));
}
pub(super) fn methods<M: UserDataMethods<NetU>>(m: &mut M) {
    m.add_method("talk", |lua, _, on: bool| {
        net(lua, |n| {
            ask(n)?;
            n.talks = on;
            Ok(())
        })
    });
    m.add_method("voice_to", |lua, _, to: String| {
        net(lua, |n| {
            ask(n)?;
            let Some(to) = To::parse(&to) else {
                return bad(format!("net.voice_to('{to}'): possible are nobody, all, team, near"));
            };
            if !n.leads() {
                return bad("net.voice_to: only the server decides who hears whom");
            }
            n.speak_to = to;
            Ok(())
        })
    });
}
/// Wie laut dieser Spieler gerade redet, 0..1
pub(super) fn level(lua: &Lua, p: &PlayerU) -> R<f32> {
    let me = net(lua, |n| Ok(n.me == Some(p.seat)))?;
    with(lua, |w| if me { w.others.calls.own } else { w.others.calls.loud.get(&p.seat).copied().unwrap_or(0.0) })
}

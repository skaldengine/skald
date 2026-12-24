//! `require("skald/net")`: zusammen spielen. Hier steht, was der Baustein `net.luau` von der Engine braucht, und wann
//! in einem Bild seine Funktionen an der Reihe sind.
mod frame;
mod heap;
mod lobby;
mod persons;
mod player;
mod sim;
mod value;
mod voice;

pub use heap::Heap;
pub(super) use sim::fields as sim_fields;
pub(super) use value::EntNet;

use super::{
    R,
    access::{V3, with},
    entity::{Ent, handle},
    error::{bad, clean},
};
use crate::net::{Deed, From, Message, Net, Past, Player, ray, round};
use mlua::{FromLua, Function, Lua, MultiValue, UserData, UserDataFields, UserDataMethods, Value};
use player::{PlayerU, who};
use skald_net::share::{Kind, Value as V};
use std::{cell::RefCell, rc::Rc};
use value::{StateU, take};

pub type SharedNet = Rc<RefCell<Net>>;

/// Funktionen des Bausteins: etwas melden, eine Figur bewegen
struct Hooks {
    hear: Function,
    walk: Function,
}

pub(super) fn register(lua: &Lua) -> R<()> {
    let open = |lua: &Lua, ()| match lua.app_data_ref::<SharedNet>() {
        Some(_) => Ok(NetU),
        None => bad("this game has no net.toml. Write one, an empty one is enough, to use skald/net"),
    };
    lua.globals().set("_net", lua.create_function(open)?)
}
fn net<T>(lua: &Lua, f: impl FnOnce(&mut Net) -> R<T>) -> R<T> {
    let n = lua.app_data_ref::<SharedNet>().map(|n| n.clone());
    match n {
        Some(n) => f(&mut n.borrow_mut()),
        None => bad("this game has no net.toml"),
    }
}
/// Platz und Nummer eines Mitspielers, für `who`
fn seat(n: &Net, k: usize) -> Option<(usize, u32)> {
    Some((k, n.players.get(k)?.as_ref()?.serial))
}
fn someone(lua: &Lua, p: Option<(usize, u32)>) -> R<Value> {
    p.map_or(Ok(Value::Nil), |(k, s)| who(lua, k, s))
}
/// Nummer einer Nachricht
fn message(n: &Net, name: &str) -> R<usize> {
    let all = &n.rules.messages;
    match all.iter().position(|m| m.name == name) {
        Some(k) => Ok(k),
        None => {
            let all: Vec<_> = all.iter().map(|m| &m.name[..]).collect();
            bad(format!("there is no [message.{name}] in net.toml. Known: {}", all.join(", ")))
        }
    }
}
/// Werte aus dem Skript, so gerundet, wie sie überall ankommen
fn pack(lua: &Lua, n: &mut Net, m: &Message, args: MultiValue) -> R<Vec<V>> {
    if args.len() > m.args.len() {
        return bad(format!("message '{}' has {} args in net.toml, not {}", m.name, m.args.len(), args.len()));
    }
    let mut all = args.into_iter();
    let one = |(k, kind): (usize, &Kind)| {
        let v = take(lua, n, &all.next().unwrap_or(Value::Nil)).and_then(|v| match v {
            V::None => Ok(v),
            v => round(kind, &v).or_else(bad),
        });
        v.or_else(|e| bad(format!("message '{}', argument {}: {}", m.name, k + 1, clean(e))))
    };
    m.args.iter().enumerate().map(one).collect()
}
/// Schicken, und zwar auch an sich selbst, wenn beide Seiten hier sind. `to`: Plätze, ohne sie alle
/// `by`: wer vor diesem Bildschirm es schickt
fn send(lua: &Lua, name: &str, by: Option<usize>, to: Option<Vec<usize>>, args: MultiValue) -> R<()> {
    net(lua, |n| {
        // In `net.move` spricht der, dessen Figur gerade geht
        let walks = || n.moving.and_then(|e| n.player_of(e)).filter(|k| n.is_local(*k));
        let by = by.or_else(walks).or(n.me);
        let k = message(n, name)?;
        let m = n.rules.messages[k].clone();
        if n.leads() && args.iter().any(Value::is_userdata) {
            // Etwas, das eben erst entstand, braucht noch seine Nummer
            with(lua, |w| n.stage.adopt(w))?;
        }
        let args = pack(lua, n, &m, args)?;
        if n.rules.roll() && m.from == From::Client {
            if to.is_some() || n.me.is_none() {
                return bad(format!("message '{name}' has from = \"client\" in net.toml, the server cannot send it"));
            }
            return match n.say_all(k, args) {
                true => Ok(()),
                false => bad(format!("message '{name}' is too long or too many wait: 240 bytes and 64 are possible")),
            };
        }
        if !n.leads() {
            if to.is_some() || m.from == From::Server {
                return bad(format!("message '{name}': only the server may send this"));
            }
            if let Some(by) = by {
                n.ask(by, k, args);
            }
            return Ok(());
        }
        if m.from == From::Client {
            if to.is_some() || by.is_none() {
                return bad(format!("message '{name}' has from = \"client\" in net.toml, the server cannot send it"));
            }
            n.deeds.push(Deed::Say { message: k, from: by, to: None, args });
            return Ok(());
        }
        // Hier hört es einer für alle, die es angeht
        let hears = |k: &usize| to.as_ref().is_none_or(|t| t.contains(k));
        if let Some(me) = n.locals().into_iter().map(|l| l.0).find(hears) {
            n.deeds.push(Deed::Say { message: k, from: None, to: Some(me), args: args.clone() });
        }
        n.tell(to.as_deref(), k, args);
        Ok(())
    })
}
struct NetU;
impl UserData for NetU {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("server", |lua, _| net(lua, |n| Ok(n.leads())));
        f.add_field_method_get("online", |lua, _| net(lua, |n| Ok(n.online())));
        // Wird in `net.move` gerade etwas wiederholt?
        f.add_field_method_get("again", |lua, _| net(lua, |n| Ok(n.repeats())));
        f.add_field_method_get("me", |lua, _| {
            let me = net(lua, |n| Ok(n.me.and_then(|k| seat(n, k))))?;
            someone(lua, me)
        });
        // Alle vor diesem Bildschirm, der erste zuerst
        f.add_field_method_get("persons", |lua, _| {
            let all: Vec<_> = net(lua, |n| Ok(n.locals().into_iter().filter_map(|l| seat(n, l.0)).collect()))?;
            all.into_iter().map(|(k, s)| who(lua, k, s)).collect::<R<Vec<_>>>()
        });
        // Code des Raums, mit dem andere hierher finden
        f.add_field_method_get("room", |lua, _| net(lua, |n| Ok(n.room_code())));
        f.add_field_method_get("hearer", |lua, _| {
            let who = net(lua, |n| Ok(n.mates.hearer.and_then(|k| seat(n, k))))?;
            someone(lua, who)
        });
        f.add_field_method_get("players", |lua, _| {
            let all: Vec<_> = net(lua, |n| Ok(n.seats().map(|(k, p)| (k, p.serial)).collect()))?;
            all.into_iter().map(|(k, s)| who(lua, k, s)).collect::<R<Vec<_>>>()
        });
        f.add_field_method_get("watchers", |lua, _| {
            let watch = |n: &Net| n.crowd().filter(|p| n.is_watcher(p.0)).map(|(k, p)| (k, p.serial)).collect();
            let all: Vec<_> = net(lua, |n| Ok(watch(n)))?;
            all.into_iter().map(|(k, s)| who(lua, k, s)).collect::<R<Vec<_>>>()
        });
        f.add_field_method_get("state", |_, _| Ok(StateU));
        voice::fields(f);
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("hook", |lua, _, (hear, walk): (Function, Function)| {
            lua.set_app_data(Hooks { hear, walk });
            net(lua, |n| {
                n.awake = true;
                Ok(())
            })
        });
        m.add_method("moves", |lua, _, on: bool| {
            net(lua, |n| {
                n.moves = on;
                Ok(())
            })
        });
        // Fehler, wenn es diese Nachricht nicht gibt
        m.add_method("knows", |lua, _, n: String| net(lua, |net| message(net, &n).map(drop)));
        m.add_method("send", |lua, _, (n, args): (String, MultiValue)| send(lua, &n, None, None, args));
        m.add_method("send_as", |lua, _, (p, n, args): (PlayerU, String, MultiValue)| {
            if !net(lua, |n| Ok(n.is_local(p.seat) && p.stays(n)))? {
                return bad("net.send_as: this player does not sit at this computer, see net.persons");
            }
            send(lua, &n, Some(p.seat), None, args)
        });
        // An einen oder an eine Liste: Eingepackt wird auch dann nur einmal
        m.add_method("send_to", |lua, _, (p, n, args): (Value, String, MultiValue)| {
            let all = match &p {
                Value::Table(t) => t.sequence_values::<PlayerU>().collect::<R<Vec<_>>>()?,
                p => vec![PlayerU::from_lua(p.clone(), lua)?],
            };
            // Wer ging, hört nichts mehr. Auf seinem Platz sitzt vielleicht schon jemand anders
            let to = net(lua, |n| Ok(all.iter().filter(|p| p.stays(n)).map(|p| p.seat).collect()))?;
            send(lua, &n, None, Some(to), args)
        });
        m.add_method("send_near", |lua, _, (at, r, n, args): (V3, f32, String, MultiValue)| {
            let near = net(lua, |n| {
                with(lua, |w| {
                    let pos = |p: &Player| p.figure.and_then(|f| w.get(f)).map(|e| e.pos);
                    // Wer zusieht, ist dort, wohin er blickt
                    let eye = |k: usize| n.eye_of(w, k).filter(|_| n.is_watcher(k)).map(|e| e.0);
                    let near =
                        n.crowd().filter(|(k, p)| pos(p).or_else(|| eye(*k)).is_some_and(|p| p.distance(at.0) <= r));
                    near.map(|p| p.0).collect::<Vec<_>>()
                })
            })?;
            send(lua, &n, None, Some(near), args)
        });
        m.add_method("player", |lua, _, e: Ent| {
            let p = net(lua, |n| Ok(n.player_of(e.0).and_then(|k| seat(n, k))))?;
            someone(lua, p)
        });
        // Wem etwas verborgen ist, der erfährt eine Weile trotzdem, wo es ist: dieser Spieler, oder alle in der Nähe
        m.add_method("reveal", |lua, _, (e, secs, whom): (Ent, f64, Value)| {
            let (who, near) = match &whom {
                Value::Nil => (None, f32::INFINITY),
                Value::Integer(m) => (None, *m as f32),
                Value::Number(m) => (None, *m as f32),
                Value::UserData(u) if u.is::<PlayerU>() => (Some(*u.borrow::<PlayerU>()?), f32::INFINITY),
                v => return bad(format!("net.reveal: expected metres or a player, got {}", v.type_name())),
            };
            net(lua, |n| match who {
                Some(p) if !p.stays(n) => Ok(()),
                _ => with(lua, |w| n.reveal(w, e.0, secs, who.map(|p| p.seat), near)),
            })
        });
        m.add_method("known_to", |lua, _, e: Ent| {
            let all: Vec<_> = net(lua, |n| Ok(n.known_to(e.0).into_iter().filter_map(|k| seat(n, k)).collect()))?;
            all.into_iter().map(|(k, s)| who(lua, k, s)).collect::<R<Vec<_>>>()
        });
        m.add_method("rewind", |lua, _, (p, f): (PlayerU, Function)| {
            let then = net(lua, |n| {
                if !p.stays(n) {
                    return Ok(None);
                }
                let own = n.players[p.seat].as_ref().and_then(|p| p.figure);
                let Some(t) = n.sees(p.seat) else { return Ok(None) };
                let Some(s) = n.role.serve() else { return Ok(None) };
                with(lua, |w| Some(s.past.go(w, t, own)))
            })?;
            let r = f.call::<MultiValue>(());
            if let Some(now) = then {
                with(lua, |w| Past::back(w, now))?;
            }
            r
        });
        m.add_method("ray", |lua, _, (from, dir, max, not): (V3, V3, f32, Option<Ent>)| {
            let Some(h) = with(lua, |w| ray(w, from.0, dir.0, max, not.map(|e| e.0)))? else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("pos", V3(h.pos))?;
            t.set("normal", V3(h.normal))?;
            t.set("dist", h.dist)?;
            if h.entity != 0 {
                t.set("entity", handle(lua, h.entity)?)?;
            }
            if let Some(p) = h.part {
                t.set("figure", handle(lua, h.entity)?)?;
                t.set("part", p + 1)?;
            }
            Ok(Some(t))
        });
        m.add_method("stats", |lua, _, ()| {
            let t = lua.create_table()?;
            for (k, v) in net(lua, |n| Ok(n.stats()))? {
                t.set(k, v)?;
            }
            Ok(t)
        });
        m.add_method("bot", |lua, _, name: Option<String>| {
            let p = net(lua, |n| match n.leads() {
                true => Ok(n.add_bot(name.as_deref().unwrap_or("Bot")).and_then(|k| seat(n, k))),
                false => bad("net.add_bot: only the server can add a player"),
            })?;
            someone(lua, p)
        });
        m.add_method("kick", |lua, _, (p, why, ban): (PlayerU, Option<String>, Option<f64>)| {
            net(lua, |n| match n.leads() {
                true if p.stays(n) => {
                    n.kick(p.seat, why.as_deref().unwrap_or("by the host"), ban.unwrap_or(0.0));
                    Ok(())
                }
                true => Ok(()),
                false => bad("net.kick: only the server can remove a player"),
            })
        });
        m.add_method("pardon", |lua, _, ()| {
            net(lua, |n| {
                n.pardon();
                Ok(())
            })
        });
        lobby::methods(m);
        persons::methods(m);
        voice::methods(m);
    }
}

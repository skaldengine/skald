//! Was über den sicheren Strom geht: Szene, Mitspieler, Beschreibungen neuer Dinge und Nachrichten der Skripte.
mod heir;
mod hurt;
mod soil;

use super::{
    Player, Rank,
    lasting::LONG,
    roll::{Fact, read_facts, write_facts},
    rules::Rules,
};
use skald_net::{
    bits::{Bad, Got, Reader, Writer},
    secret::Key,
    share::{Kind, Texts, Value},
};

pub use heir::{Heir, Peer};
pub use hurt::Hurt;
pub use soil::Soil;

/// Bits für die Art eines Briefs
const KINDS: u32 = 5;
/// Letztes Byte einer Karte: zwei Bits Art, sechs Bits Szene
pub const STATE: u8 = 0;
pub const SAY: u8 = 1 << 6;
pub const VOICE: u8 = 2 << 6;
/// Die Bits der Art
pub const SORT: u8 = 3 << 6;
pub fn mark(kind: u8, epoch: u8) -> u8 {
    kind | epoch & 63
}
#[derive(Clone, Debug, PartialEq)]
pub enum Letter {
    /// Diese Szene laden. `session`: Lauf des Servers
    Begin {
        session: u64,
        epoch: u8,
        scene: String,
    },
    /// Liste der Mitspieler: Platz, Name, Bot, da, Ping, was er darf
    Roster(Vec<(usize, String, bool, bool, u16, Rank)>),
    /// Beschreibung mit dieser Nummer
    Kind(u32, String),
    /// Diese Dinge der Szene gibt es nicht mehr
    Gone(Vec<u32>),
    /// Vom Gast: Die Szene steht
    Ready {
        epoch: u8,
    },
    /// Vom Gastgeber im Modell `rollback`: Szene, womit sie begann, und alle Eingaben bis zum Schritt `to`
    Round {
        session: u64,
        epoch: u8,
        scene: String,
        seed: u64,
        store: String,
        to: u32,
        data: Vec<u8>,
    },
    /// Sein Stand an diesem Schritt, weil der des Gastes anders ist
    Facts {
        step: u32,
        all: Vec<Fact>,
    },
    /// Vom Server: was sich an der Simulation der Szene änderte. Vom Gast: worum er sie bittet
    Sim(Vec<u8>),
    Hurt(Hurt),
    /// Gefällte Pflanzen
    Felled(Vec<u64>),
    /// Gegraben oder aufgeschüttet
    Soil(Soil),
    /// Vom Gast: Er könnte weitermachen, wenn der Server geht. Sein Schlüssel dafür
    Able(Key),
    /// `None`: niemand
    Heir(Option<Heir>),
    /// Nur an den Nachfolger: wer dann zu ihm kommt
    Will(Vec<Peer>),
    /// Nur Platz und Ping, jede Sekunde
    Pings(Vec<(usize, u16)>),
    /// Vom Gast: Er sitzt neben dem, der dieses Geheimnis hat, und braucht die Welt nicht selbst
    With([u8; 16]),
    /// Nachricht eines Skripts. `at`: Augenblick, den der Absender sah, oder Schritt des Servers
    Say {
        message: usize,
        at: u32,
        args: Vec<Value>,
    },
    /// Vom Gast: ein Befehl an den Server, und dessen Antwort
    Order(String),
    Answer(String),
}
/// Millisekunden, so wie sie hinausgehen
pub fn whole(ping: f32) -> u16 {
    ping.round().clamp(0.0, 9999.0) as u16
}
pub fn roster(all: &[Option<Player>]) -> Letter {
    let one = |(k, p): (usize, &Option<Player>)| {
        p.as_ref().map(|p| (k, p.name.clone(), p.bot, p.here, whole(p.ping), p.rank))
    };
    Letter::Roster(all.iter().enumerate().filter_map(one).collect())
}
impl Letter {
    pub fn write(&self, r: &Rules) -> Vec<u8> {
        let mut w = Writer::new();
        match self {
            Letter::Begin { session, epoch, scene } => {
                w.put(1, KINDS);
                w.long(*session);
                w.put(*epoch as u32, 8);
                w.text(scene);
            }
            Letter::Sim(b) => {
                w.put(0, KINDS);
                w.blob(b);
            }
            Letter::Roster(all) => {
                w.put(2, KINDS);
                w.small(all.len() as u32);
                for (k, name, bot, here, ping, rank) in all {
                    w.put(*k as u32, 6);
                    w.text(name);
                    w.bit(*bot);
                    w.bit(*here);
                    w.small(*ping as u32);
                    w.put(*rank as u32, 2);
                }
            }
            Letter::Kind(n, t) => {
                w.put(3, KINDS);
                w.small(*n);
                w.text(t);
            }
            Letter::Gone(ids) => {
                w.put(4, KINDS);
                w.small(ids.len() as u32);
                ids.iter().for_each(|i| w.small(*i));
            }
            Letter::Ready { epoch } => {
                w.put(5, KINDS);
                w.put(*epoch as u32, 8);
            }
            Letter::Say { message, at, args } => {
                w.put(6, KINDS);
                w.small(*message as u32);
                w.put(*at, 32);
                write_args(&mut w, &r.messages[*message].args, args);
            }
            Letter::Round { session, epoch, scene, seed, store, to, data } => {
                w.put(7, KINDS);
                w.long(*session);
                w.put(*epoch as u32, 8);
                w.text(scene);
                w.long(*seed);
                w.text(store);
                w.put(*to, 32);
                w.blob(data);
            }
            Letter::Facts { step, all } => {
                w.put(8, KINDS);
                w.put(*step, 32);
                write_facts(&mut w, all);
            }
            Letter::Hurt(h) => {
                w.put(9, KINDS);
                h.write(&mut w);
            }
            Letter::Felled(ids) => {
                w.put(10, KINDS);
                w.small(ids.len() as u32);
                ids.iter().for_each(|i| w.long(*i));
            }
            Letter::Soil(s) => {
                w.put(18, KINDS);
                s.write(&mut w);
            }
            Letter::Able(k) => {
                w.put(11, KINDS);
                w.bytes(k);
            }
            Letter::Heir(h) => {
                w.put(12, KINDS);
                w.bit(h.is_some());
                h.iter().for_each(|h| h.write(&mut w));
            }
            Letter::Will(all) => {
                w.put(13, KINDS);
                w.small(all.len() as u32);
                all.iter().for_each(|p| p.write(&mut w));
            }
            Letter::Pings(all) => {
                w.put(14, KINDS);
                w.small(all.len() as u32);
                for (k, ping) in all {
                    w.put(*k as u32, 6);
                    w.small(*ping as u32);
                }
            }
            Letter::With(secret) => {
                w.put(15, KINDS);
                w.bytes(secret);
            }
            Letter::Order(t) => {
                w.put(16, KINDS);
                w.text(t);
            }
            Letter::Answer(t) => {
                w.put(17, KINDS);
                w.text(t);
            }
        }
        w.done()
    }
    pub fn read(b: &[u8], rules: &Rules) -> Got<Self> {
        let mut r = Reader::new(b);
        let count = |r: &mut Reader, most: u32| r.small().and_then(|n| if n > most { Err(Bad("list")) } else { Ok(n) });
        Ok(match r.get(KINDS)? {
            0 => Letter::Sim(r.blob(4 << 20)?),
            1 => Letter::Begin { session: r.long()?, epoch: r.get(8)? as u8, scene: r.text(200)? },
            2 => {
                let one = |r: &mut Reader| {
                    let (k, name) = (r.get(6)? as usize, r.text(64)?);
                    let (bot, here, ping) = (r.bit()?, r.bit()?, r.small()?.min(9999) as u16);
                    Ok((k, name, bot, here, ping, Rank::of(r.get(2)?)))
                };
                let n = count(&mut r, 64)?;
                Letter::Roster((0..n).map(|_| one(&mut r)).collect::<Got<_>>()?)
            }
            3 => Letter::Kind(r.small()?, r.text(1 << 20)?),
            4 => {
                let n = count(&mut r, 1 << 20)?;
                Letter::Gone((0..n).map(|_| r.small()).collect::<Got<_>>()?)
            }
            5 => Letter::Ready { epoch: r.get(8)? as u8 },
            6 => {
                let message = r.small()? as usize;
                let at = r.get(32)?;
                let m = rules.messages.get(message).ok_or(Bad("message"))?;
                Letter::Say { message, at, args: read_args(&mut r, &m.args)? }
            }
            7 => Letter::Round {
                session: r.long()?,
                epoch: r.get(8)? as u8,
                scene: r.text(200)?,
                seed: r.long()?,
                store: r.text(1 << 20)?,
                to: r.get(32)?,
                data: r.blob(4 << 20)?,
            },
            8 => Letter::Facts { step: r.get(32)?, all: read_facts(&mut r)? },
            9 => Letter::Hurt(Hurt::read(&mut r)?),
            10 => {
                let n = count(&mut r, 1 << 16)?;
                Letter::Felled((0..n).map(|_| r.long()).collect::<Got<_>>()?)
            }
            11 => Letter::Able(heir::key(&mut r)?),
            12 => Letter::Heir(if r.bit()? { Some(Heir::read(&mut r)?) } else { None }),
            13 => {
                let n = count(&mut r, 64)?;
                Letter::Will((0..n).map(|_| Peer::read(&mut r)).collect::<Got<_>>()?)
            }
            14 => {
                let n = count(&mut r, 64)?;
                let one = |_| Ok((r.get(6)? as usize, r.small()?.min(9999) as u16));
                Letter::Pings((0..n).map(one).collect::<Got<_>>()?)
            }
            15 => Letter::With(r.bytes(16)?.try_into().map_err(|_| Bad("secret"))?),
            16 => Letter::Order(r.text(LONG)?),
            17 => Letter::Answer(r.text(1 << 16)?),
            18 => Letter::Soil(Soil::read(&mut r)?),
            _ => return Err(Bad("letter")),
        })
    }
}
/// `nil` am Ende oder dazwischen ist erlaubt und kostet ein Bit
pub fn write_args(w: &mut Writer, kinds: &[Kind], args: &[Value]) {
    let mut texts = Texts::default();
    for (k, v) in kinds.iter().zip(args) {
        let mut old = vec![0; k.cells()];
        k.blank(&mut old);
        let mut new = old.clone();
        let some = *v != Value::None && k.pack(v, &mut texts, &mut new).is_ok();
        w.bit(some);
        if some {
            k.write(w, &old, &new, &texts);
        }
    }
}
pub fn read_args(r: &mut Reader, kinds: &[Kind]) -> Got<Vec<Value>> {
    let mut texts = Texts::default();
    let one = |k: &Kind| {
        if !r.bit()? {
            return Ok(Value::None);
        }
        let mut old = vec![0; k.cells()];
        k.blank(&mut old);
        let mut new = old.clone();
        k.read(r, &old, &mut new, &mut texts)?;
        Ok(k.unpack(&new, &texts))
    };
    kinds.iter().map(one).collect()
}

#[cfg(test)]
mod tests;

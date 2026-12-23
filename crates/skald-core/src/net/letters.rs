//! Was über den sicheren Strom geht: Szene, Mitspieler, Beschreibungen neuer Dinge und Nachrichten der Skripte.
use super::{
    Player,
    roll::{Fact, read_facts, write_facts},
    rules::Rules,
    stage::Name,
};
use crate::world::Broken;
use glam::Vec3;
use skald_net::{
    bits::{Bad, Got, Reader, Writer},
    share::{Kind, Texts, Value},
};

/// Letztes Byte einer Karte: zwei Bits Art, sechs Bits Szene
pub const STATE: u8 = 0;
pub const SAY: u8 = 1 << 6;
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
    /// Liste der Mitspieler: Platz, Name, Bot, da, Ping
    Roster(Vec<(usize, String, bool, bool, u16)>),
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
    Hurt(Hurt),
    /// Gefällte Pflanzen
    Felled(Vec<u64>),
    /// Nachricht eines Skripts. `at`: Augenblick, den der Absender sah, oder Schritt des Servers
    Say {
        message: usize,
        at: u32,
        args: Vec<Value>,
    },
}
/// Etwas ist zerbrochen oder wieder ganz. `late`: schon vor einer Weile
#[derive(Clone, Debug, PartialEq)]
pub struct Hurt {
    pub name: Name,
    pub how: Broken,
    /// Ort und Stoß
    pub hit: Option<(Vec3, Vec3)>,
    pub late: bool,
}
impl Hurt {
    fn write(&self, w: &mut Writer) {
        let (net, n) = match self.name {
            Name::Net(n) => (true, n as u32),
            Name::Scene(n) => (false, n),
        };
        w.bit(net);
        w.small(n);
        w.blob(&self.how.torn);
        w.bit(self.how.fallen);
        w.bit(self.late);
        w.bit(self.hit.is_some());
        let hit = self.hit.iter().flat_map(|h| [h.0, h.1]).flat_map(|v| v.to_array());
        hit.for_each(|v| w.float(v));
    }
    fn read(r: &mut Reader) -> Got<Self> {
        let (net, n) = (r.bit()?, r.small()?);
        let name = if net { Name::Net(n as u16) } else { Name::Scene(n) };
        let how = Broken { torn: r.blob(1 << 14)?, fallen: r.bit()? };
        let late = r.bit()?;
        let hit = if r.bit()? { Some((vector(r)?, vector(r)?)) } else { None };
        Ok(Self { name, how, hit, late })
    }
}
fn vector(r: &mut Reader) -> Got<Vec3> {
    Ok(Vec3::new(r.float()?, r.float()?, r.float()?))
}
pub fn roster(all: &[Option<Player>]) -> Letter {
    let one = |(k, p): (usize, &Option<Player>)| {
        p.as_ref().map(|p| (k, p.name.clone(), p.bot, p.here, p.ping.round().clamp(0.0, 9999.0) as u16))
    };
    Letter::Roster(all.iter().enumerate().filter_map(one).collect())
}
impl Letter {
    pub fn write(&self, r: &Rules) -> Vec<u8> {
        let mut w = Writer::new();
        match self {
            Letter::Begin { session, epoch, scene } => {
                w.put(1, 4);
                w.long(*session);
                w.put(*epoch as u32, 8);
                w.text(scene);
            }
            Letter::Roster(all) => {
                w.put(2, 4);
                w.small(all.len() as u32);
                for (k, name, bot, here, ping) in all {
                    w.put(*k as u32, 6);
                    w.text(name);
                    w.bit(*bot);
                    w.bit(*here);
                    w.small(*ping as u32);
                }
            }
            Letter::Kind(n, t) => {
                w.put(3, 4);
                w.small(*n);
                w.text(t);
            }
            Letter::Gone(ids) => {
                w.put(4, 4);
                w.small(ids.len() as u32);
                ids.iter().for_each(|i| w.small(*i));
            }
            Letter::Ready { epoch } => {
                w.put(5, 4);
                w.put(*epoch as u32, 8);
            }
            Letter::Say { message, at, args } => {
                w.put(6, 4);
                w.small(*message as u32);
                w.put(*at, 32);
                write_args(&mut w, &r.messages[*message].args, args);
            }
            Letter::Round { session, epoch, scene, seed, store, to, data } => {
                w.put(7, 4);
                w.long(*session);
                w.put(*epoch as u32, 8);
                w.text(scene);
                w.long(*seed);
                w.text(store);
                w.put(*to, 32);
                w.blob(data);
            }
            Letter::Facts { step, all } => {
                w.put(8, 4);
                w.put(*step, 32);
                write_facts(&mut w, all);
            }
            Letter::Hurt(h) => {
                w.put(9, 4);
                h.write(&mut w);
            }
            Letter::Felled(ids) => {
                w.put(10, 4);
                w.small(ids.len() as u32);
                ids.iter().for_each(|i| w.long(*i));
            }
        }
        w.done()
    }
    pub fn read(b: &[u8], rules: &Rules) -> Got<Self> {
        let mut r = Reader::new(b);
        let count = |r: &mut Reader, most: u32| r.small().and_then(|n| if n > most { Err(Bad("list")) } else { Ok(n) });
        Ok(match r.get(4)? {
            1 => Letter::Begin { session: r.long()?, epoch: r.get(8)? as u8, scene: r.text(200)? },
            2 => {
                let one = |r: &mut Reader| {
                    Ok((r.get(6)? as usize, r.text(64)?, r.bit()?, r.bit()?, r.small()?.min(9999) as u16))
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
mod tests {
    use super::*;
    #[test]
    fn letters_arrive_and_nonsense_does_not_hurt() {
        let r = Rules::parse("[message.a]\nargs = [\"text 9\", \"0..9\", \"vector\", \"entity\", \"player\"]").unwrap();
        let say = |args: Vec<Value>| Letter::Say { message: 0, at: 77, args };
        let all = [
            Letter::Begin { session: 5, epoch: 2, scene: "a".into() },
            Letter::Roster(vec![(3, "Ada".into(), false, true, 80)]),
            Letter::Kind(3, "{}".into()),
            Letter::Gone(vec![1, 70_000]),
            Letter::Ready { epoch: 9 },
            Letter::Round {
                session: 1 << 40,
                epoch: 3,
                scene: "b".into(),
                seed: 7,
                store: "{}".into(),
                to: 90,
                data: vec![1, 2, 3],
            },
            Letter::Hurt(Hurt {
                name: Name::Net(7),
                how: Broken { torn: vec![255, 3], fallen: false },
                hit: Some((Vec3::X, Vec3::Y)),
                late: true,
            }),
            Letter::Felled(vec![1, u64::MAX]),
            Letter::Facts { step: 60, all: vec![Fact { ent: 900, what: 3, bits: u32::MAX }] },
            say(vec![
                Value::Text("hi".into()),
                Value::Number(4.0),
                Value::Vector(Vec3::X),
                Value::Thing(4),
                Value::None,
            ]),
        ];
        for l in &all {
            assert_eq!(Letter::read(&l.write(&r), &r).unwrap(), *l);
        }
        let mut d = skald_net::line::Dice(1);
        for _ in 0..30_000 {
            let b: Vec<u8> = (0..d.below(40)).map(|_| d.next() as u8).collect();
            let _ = Letter::read(&b, &r);
        }
    }
}

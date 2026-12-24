//! Die Pakete zwischen einem Rechner und dem Vermittler, und die, mit denen zwei prüfen, ob sie ihn noch brauchen.
use super::Chair;
use crate::{
    bits::{Bad, Got, Reader, Writer},
    directory::{read_addr, write_addr},
    door::greet::head,
    secret::{Key, same, seal},
};
use std::net::SocketAddr;

/// „Ich sitze in diesem Raum“, am Anfang und dann alle paar Sekunden
pub const SIT: u8 = 0x30;
pub const SAT: u8 = 0x31;
pub const NO: u8 = 0x32;
pub const COOKIE: u8 = 0x33;
/// Ein vermitteltes Paket
pub const PASS: u8 = 0x34;
/// „Stell mich ihm vor“
pub const MEET: u8 = 0x35;
pub const PEER: u8 = 0x36;
pub const GONE: u8 = 0x37;
/// Direkt zwischen zweien
pub const PROBE: u8 = 0x38;
pub const ECHO: u8 = 0x39;
/// „Wer bist du?“ Der Vermittler kennt den Absender eines Pakets nicht oder nicht mehr
pub const WHO: u8 = 0x3a;
/// Fassung dieser Pakete, unabhängig von allen anderen: Ein Vermittler dient auch Spielen, die älter sind als er
const FORM: u32 = 1;
/// Fragen sind aufgefüllt, damit keine Antwort ohne Keks länger ist
const PADDED: usize = 600;
/// So viel kommt vor jedes vermittelte Paket: [`PASS`] und ein Platz
pub const WRAP: usize = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum No {
    Form,
    Unknown,
    Taken,
    Full,
    Many,
    Busy,
}
impl No {
    pub fn text(self) -> &'static str {
        match self {
            No::Form => "the relay speaks another version, one side needs an update",
            No::Unknown => "there is no room with this code",
            No::Taken => "this room belongs to somebody else",
            No::Full => "this room is full",
            No::Many => "the relay does not take more connections from this address",
            No::Busy => "the relay has no space for another room",
        }
    }
    fn read(r: &mut Reader) -> Got<Self> {
        let all = [No::Form, No::Unknown, No::Taken, No::Full, No::Many, No::Busy];
        all.into_iter().nth(r.get(8)? as usize).ok_or(Bad("refusal"))
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sit {
    pub room: u32,
    pub gate: [u8; 16],
    /// Selbst gewürfelt. Bekommt derselbe hinter seinem Router eine neue Adresse, behält er damit seinen Platz
    pub me: u64,
    /// Er ist der Gastgeber
    pub lead: bool,
    /// Andere dürfen seine Adresse erfahren
    pub direct: bool,
    /// Adresse im eigenen Haus, nur für andere aus demselben
    pub near: Option<SocketAddr>,
    /// Platz, den er vor einem Neustart des Vermittlers hatte
    pub was: Option<Chair>,
}
fn put_chair(w: &mut Writer, c: Chair) {
    w.put(c.house as u32, 16);
    w.put(c.number as u32, 16);
}
fn get_chair(r: &mut Reader) -> Got<Chair> {
    let c = Chair { house: r.get(16)? as u16, number: r.get(16)? as u16 };
    if c.number == 0 { Err(Bad("place")) } else { Ok(c) }
}
fn sixteen(r: &mut Reader) -> Got<[u8; 16]> {
    r.bytes(16)?.try_into().map_err(|_| Bad("sixteen bytes"))
}
fn maybe<T>(r: &mut Reader, f: impl FnOnce(&mut Reader) -> Got<T>) -> Got<Option<T>> {
    if r.bit()? { f(r).map(Some) } else { Ok(None) }
}
pub fn sit(nonce: u64, cookie: &[u8; 16], s: &Sit) -> Vec<u8> {
    let mut w = head(SIT, nonce);
    w.put(FORM, 8);
    w.bytes(cookie);
    w.put(s.room, 32);
    w.bytes(&s.gate);
    w.long(s.me);
    w.bit(s.lead);
    w.bit(s.direct);
    w.bit(s.near.is_some());
    s.near.iter().for_each(|a| write_addr(&mut w, *a));
    w.bit(s.was.is_some());
    s.was.iter().for_each(|c| put_chair(&mut w, *c));
    let mut b = w.done();
    b.resize(PADDED, 0);
    b
}
/// Keks und Frage. `Ok(None)`: eine andere Fassung
pub fn read_sit(r: &mut Reader, len: usize) -> Got<Option<([u8; 16], Sit)>> {
    if len < PADDED {
        return Err(Bad("a question has a fixed length"));
    }
    if r.get(8)? != FORM {
        return Ok(None);
    }
    let cookie = sixteen(r)?;
    let (room, gate, me) = (r.get(32)?, sixteen(r)?, r.long()?);
    let (lead, direct) = (r.bit()?, r.bit()?);
    let s = Sit { room, gate, me, lead, direct, near: maybe(r, read_addr)?, was: maybe(r, get_chair)? };
    Ok(Some((cookie, s)))
}
/// Antworten des Vermittlers. Die Nummer der Frage kommt in jeder zurück
#[derive(Debug, PartialEq)]
pub enum Reply {
    Cookie([u8; 16]),
    Sat { own: Chair, host: Option<Chair> },
    No(No),
    Peer { who: Chair, at: SocketAddr, near: Option<SocketAddr>, key: [u8; 16] },
}
impl Reply {
    pub fn write(&self, nonce: u64) -> Vec<u8> {
        let kind = match self {
            Reply::Cookie(_) => COOKIE,
            Reply::Sat { .. } => SAT,
            Reply::No(_) => NO,
            Reply::Peer { .. } => PEER,
        };
        let mut w = head(kind, nonce);
        match self {
            Reply::Cookie(c) => w.bytes(c),
            Reply::Sat { own, host } => {
                put_chair(&mut w, *own);
                w.bit(host.is_some());
                host.iter().for_each(|c| put_chair(&mut w, *c));
            }
            Reply::No(n) => w.put(*n as u32, 8),
            Reply::Peer { who, at, near, key } => {
                put_chair(&mut w, *who);
                write_addr(&mut w, *at);
                w.bit(near.is_some());
                near.iter().for_each(|a| write_addr(&mut w, *a));
                w.bytes(key);
            }
        }
        w.done()
    }
    pub fn read(kind: u8, r: &mut Reader) -> Got<Self> {
        Ok(match kind {
            COOKIE => Reply::Cookie(sixteen(r)?),
            SAT => Reply::Sat { own: get_chair(r)?, host: maybe(r, get_chair)? },
            NO => Reply::No(No::read(r)?),
            PEER => {
                let (who, at) = (get_chair(r)?, read_addr(r)?);
                Reply::Peer { who, at, near: maybe(r, read_addr)?, key: sixteen(r)? }
            }
            _ => return Err(Bad("answer")),
        })
    }
}
pub fn meet(nonce: u64, who: Chair) -> Vec<u8> {
    let mut w = head(MEET, nonce);
    put_chair(&mut w, who);
    w.done()
}
pub fn read_meet(r: &mut Reader) -> Got<Chair> {
    get_chair(r)
}
/// `me`: Sonst könnte jeder unter fremder Adresse andere abmelden
pub fn gone(nonce: u64, me: u64) -> Vec<u8> {
    let mut w = head(GONE, nonce);
    w.long(me);
    w.done()
}
/// Platz vor ein vermitteltes Paket schreiben: zum Vermittler der des Ziels, von ihm der des Absenders
pub fn label(b: &mut [u8], c: Chair) {
    b[0] = PASS;
    b[1..3].copy_from_slice(&c.house.to_be_bytes());
    b[3..WRAP].copy_from_slice(&c.number.to_be_bytes());
}
pub fn read_label(b: &[u8]) -> Option<Chair> {
    let [PASS, a, b, c, d, _, ..] = *b else { return None };
    Some(Chair { house: u16::from_be_bytes([a, b]), number: u16::from_be_bytes([c, d]) })
}
/// Probe und Echo: Nummer des Absenders im Raum, laufende Nummer, Prüfwert. Den Schlüssel haben nur diese zwei
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Probe {
    pub echo: bool,
    pub from: u16,
    pub count: u64,
    seal: [u8; 16],
}
impl Probe {
    pub fn new(echo: bool, from: u16, count: u64, key: &Key) -> Self {
        let seal = seal(key, b"path", &[&[echo as u8], &from.to_le_bytes(), &count.to_le_bytes()]);
        Self { echo, from, count, seal }
    }
    pub fn is_real(&self, key: &Key) -> bool {
        same(&self.seal, &Self::new(self.echo, self.from, self.count, key).seal)
    }
    pub fn write(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.put(if self.echo { ECHO } else { PROBE } as u32, 8);
        w.put(self.from as u32, 16);
        w.long(self.count);
        w.bytes(&self.seal);
        w.done()
    }
    pub fn read(data: &[u8]) -> Got<Self> {
        let mut r = Reader::new(data);
        let echo = match r.get(8)? as u8 {
            ECHO => true,
            PROBE => false,
            _ => return Err(Bad("probe")),
        };
        Ok(Self { echo, from: r.get(16)? as u16, count: r.long()?, seal: sixteen(&mut r)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::door::greet::read_head;
    #[test]
    fn everything_comes_back_as_it_was_sent() {
        let (at, c) = (SocketAddr::from(([10, 0, 0, 1], 99)), Chair { house: 3, number: 700 });
        for (near, was) in [(None, None), (Some(at), None), (None, Some(c)), (Some(at), Some(c))] {
            let s = Sit { room: 1 << 24, gate: [7; 16], me: 5, lead: near.is_some(), direct: true, near, was };
            let b = sit(9, &[1; 16], &s);
            let (kind, _, nonce, mut r) = read_head(&b).unwrap();
            assert_eq!((kind, nonce, b.len()), (SIT, 9, PADDED));
            assert_eq!(read_sit(&mut r, b.len()).unwrap(), Some(([1; 16], s)));
        }
        let key = [4; 16];
        let all = [
            Reply::Cookie([3; 16]),
            Reply::Sat { own: c, host: None },
            Reply::Sat { own: c, host: Some(Chair { house: 0, number: 1 }) },
            Reply::No(No::Busy),
            Reply::Peer { who: c, at, near: Some(at), key },
        ];
        for a in all {
            let b = a.write(77);
            let (kind, _, nonce, mut r) = read_head(&b).unwrap();
            assert!(b.len() < PADDED && nonce == 77);
            assert_eq!(Reply::read(kind, &mut r), Ok(a));
        }
    }
    #[test]
    fn a_probe_belongs_to_one_pair() {
        let p = Probe::new(false, 3, 12, &[1; 32]);
        let q = Probe::read(&p.write()).unwrap();
        assert!(q == p && q.is_real(&[1; 32]) && !q.is_real(&[2; 32]));
        assert!(!Probe { from: 4, ..q }.is_real(&[1; 32]) && !Probe { echo: true, ..q }.is_real(&[1; 32]));
    }
    #[test]
    fn a_label_needs_something_behind_it() {
        let (mut b, c) = ([0; 6], Chair { house: 258, number: 772 });
        label(&mut b, c);
        assert_eq!((read_label(&b), read_label(&b[..5])), (Some(c), None));
    }
}

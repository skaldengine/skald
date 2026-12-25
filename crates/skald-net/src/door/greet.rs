//! Die Pakete vor einer Verbindung: anklopfen, Keks, Annahme, Absage, und die Suche nach Spielen.
use super::{bare, plain};
use crate::{
    bits::{Bad, Got, Reader, Writer},
    line::MTU,
    secret::Key,
};

pub const KNOCK: u8 = 0x10;
pub const COOKIE: u8 = 0x11;
pub const ACCEPT: u8 = 0x12;
pub const REFUSE: u8 = 0x13;
pub const ASK: u8 = 0x14;
pub const TELL: u8 = 0x15;
/// Ein Winken, damit der eigene Router Antworten von dort durchlässt
pub const WAVE: u8 = 0x16;
const MAGIC: [u8; 4] = *b"SKLD";
/// Fassung dieser Pakete und aller danach
pub const VERSION: u8 = 8;
/// Eine Frage ist nie kürzer als ihre Antwort
const PADDED: usize = 600;

pub(crate) fn head(kind: u8, nonce: u64) -> Writer {
    let mut w = Writer::new();
    w.put(kind as u32, 8);
    w.bytes(&MAGIC);
    w.put(VERSION as u32, 8);
    w.long(nonce);
    w
}
/// Art, Fassung, Nummer des Fragenden und der Rest
pub(crate) fn read_head(data: &[u8]) -> Got<(u8, u8, u64, Reader<'_>)> {
    let mut r = Reader::new(data);
    let kind = r.get(8)? as u8;
    if r.bytes(4)? != MAGIC {
        return Err(Bad("not a packet of this engine"));
    }
    let v = r.get(8)? as u8;
    Ok((kind, v, r.long()?, r))
}
pub(super) struct Knock {
    pub version: u8,
    pub game: u64,
    pub nonce: u64,
    pub cookie: [u8; 16],
    pub noise: Vec<u8>,
}
pub(super) fn knock(k: &Knock) -> Vec<u8> {
    let mut w = head(KNOCK, k.nonce);
    w.long(k.game);
    w.bytes(&k.cookie);
    w.blob(&k.noise);
    let mut v = w.done();
    // Aufgefüllt: Niemand kann den Server benutzen, um aus wenig Verkehr viel zu machen
    v.resize(MTU, 0);
    v
}
pub(super) fn read_knock(data: &[u8]) -> Got<Knock> {
    if data.len() != MTU {
        return Err(Bad("a knock has a fixed length"));
    }
    let (_, version, nonce, mut r) = read_head(data)?;
    let game = r.long()?;
    let cookie = r.bytes(16)?.try_into().map_err(|_| Bad("cookie"))?;
    Ok(Knock { version, game, nonce, cookie, noise: r.blob(120)? })
}
/// So viele Bytes sagt ein Spiel über sich selbst
pub const TAGS: usize = 128;
/// Was man über ein Spiel erfährt, bevor man mitspielt
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub name: String,
    pub scene: String,
    pub players: u8,
    pub most: u8,
    pub locked: bool,
    pub key: Key,
    /// Fassung der Spieldateien
    pub version: u64,
    /// Was das Spiel selbst dazu sagt, etwa Karte und Spielart
    pub tags: String,
}
impl Info {
    pub fn write(&self, w: &mut Writer) {
        let short = |t: &str, most: usize| {
            t.chars()
                .scan(0, |n, c| {
                    (*n + c.len_utf8() <= most).then(|| {
                        *n += c.len_utf8();
                        c
                    })
                })
                .collect::<String>()
        };
        w.text(&short(&self.name, 64));
        w.text(&short(&self.scene, 64));
        w.put(self.players as u32, 8);
        w.put(self.most as u32, 8);
        w.bit(self.locked);
        w.bytes(&self.key);
        w.long(self.version);
        w.text(&short(&self.tags, TAGS));
    }
    pub fn read(r: &mut Reader) -> Got<Self> {
        Ok(Self {
            name: bare(&r.text(64)?),
            scene: plain(&r.text(64)?),
            players: r.get(8)? as u8,
            most: r.get(8)? as u8,
            locked: r.bit()?,
            key: r.bytes(32)?.try_into().map_err(|_| Bad("key"))?,
            version: r.long()?,
            tags: plain(&r.text(TAGS)?),
        })
    }
}
/// „Welche Spiele gibt es hier?“
pub fn ask(game: u64, nonce: u64) -> Vec<u8> {
    let mut w = head(ASK, nonce);
    w.long(game);
    let mut v = w.done();
    v.resize(PADDED, 0);
    v
}
pub fn read_ask(data: &[u8]) -> Got<(u64, u64)> {
    let (_, v, nonce, mut r) = read_head(data)?;
    if data.len() < PADDED || v != VERSION {
        return Err(Bad("question"));
    }
    Ok((r.long()?, nonce))
}
pub fn tell(nonce: u64, info: &Info) -> Vec<u8> {
    let mut w = head(TELL, nonce);
    info.write(&mut w);
    w.done()
}
pub fn read_tell(data: &[u8]) -> Got<(u64, Info)> {
    let (kind, v, nonce, mut r) = read_head(data)?;
    if kind != TELL || v != VERSION {
        return Err(Bad("answer"));
    }
    Ok((nonce, Info::read(&mut r)?))
}
pub fn wave() -> Vec<u8> {
    head(WAVE, 0).done()
}
pub fn is_wave(data: &[u8]) -> bool {
    data.first() == Some(&WAVE)
}
/// Warum jemand nicht hereinkommt, noch bevor er eine Verbindung hat
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum No {
    Full = 1,
    Game = 2,
    Version = 3,
    Banned = 4,
    Crowd = 5,
}
impl No {
    pub fn told(code: u32, theirs: u8) -> &'static str {
        match code {
            3 if theirs < VERSION => "that server runs an older version of the engine and has to be updated",
            3 if theirs > VERSION => "that server runs a newer version of the engine, update this game",
            _ => Self::text(code),
        }
    }
    pub fn text(code: u32) -> &'static str {
        match code {
            1 => "the game is full",
            2 => "that server runs another game",
            3 => "that server runs another version of the engine",
            4 => "this server does not let you in",
            5 => "too many players of that server share your address",
            _ => "the server refused",
        }
    }
}

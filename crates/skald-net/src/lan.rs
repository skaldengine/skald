//! Spiele finden: im eigenen Netz mit einem Rundruf, weiter weg über ein Verzeichnis.
use crate::{
    directory::{Answer, answer, seek},
    door::{Info, ask, read_tell},
    line::{Line, MS, SEC, Time},
};
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, SocketAddr},
};

/// Mehr Spiele merkt sich niemand. Jedes davon wird alle zwei Sekunden gefragt
const MOST: usize = 500;
/// Anschlüsse, an denen Server gewöhnlich warten
pub const PORTS: std::ops::Range<u16> = 7461..7469;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub info: Info,
    /// Millisekunden, `None` über das Verzeichnis, solange er selbst nicht geantwortet hat
    pub ping: Option<f32>,
    seen: Time,
    /// Steht im Verzeichnis, nicht im eigenen Netz
    pub far: bool,
}
pub struct Finder {
    line: Box<dyn Line>,
    game: u64,
    local: bool,
    next: Time,
    asked: (u64, Time),
    /// Nummer der Fragen an das Verzeichnis, bleibt dieselbe
    nonce: u64,
    pub games: BTreeMap<SocketAddr, Found>,
    pub directory: Option<SocketAddr>,
    cookie: [u8; 16],
}
impl Finder {
    /// `local`: nur an diesem Rechner suchen
    #[cfg(feature = "udp")]
    pub fn new(game: u64, local: bool) -> std::io::Result<Self> {
        Ok(Self::over(Box::new(crate::line::Udp::open(0, local)?), game, local))
    }
    pub fn over(line: Box<dyn Line>, game: u64, local: bool) -> Self {
        Self {
            line,
            game,
            local,
            next: 0,
            asked: (0, 0),
            nonce: u64::from_le_bytes(crate::secret::random()),
            games: BTreeMap::new(),
            directory: None,
            cookie: [0; 16],
        }
    }
    /// Fragen und Antworten lesen. `true`: Die Liste ist eine andere
    pub fn pump(&mut self, now: Time) -> bool {
        let old = self.games.len();
        let mut new = false;
        let mut buf = [0; 2048];
        for _ in 0..500 {
            let Some((n, from)) = self.line.recv(&mut buf) else { break };
            if Some(from) == self.directory {
                match answer(&buf[..n], self.nonce) {
                    Ok(Answer::Cookie(c)) => (self.cookie, self.next) = (c, now),
                    Ok(Answer::Games(all)) => {
                        for (at, info) in all {
                            let ping = self.games.get(&at).and_then(|g| g.ping);
                            new |= self.put(at, Found { info, ping, seen: now, far: true });
                        }
                    }
                    Err(_) => {}
                }
            } else if let Ok((nonce, info)) = read_tell(&buf[..n])
                && nonce == self.asked.0
            {
                let ping = Some(now.saturating_sub(self.asked.1) as f32 / MS as f32);
                let far = self.games.get(&from).is_some_and(|g| g.far);
                new |= self.put(from, Found { info, ping, seen: now, far });
            }
        }
        self.games.retain(|_, g| now.saturating_sub(g.seen) < 7 * SEC);
        if now >= self.next {
            self.next = now + 2 * SEC;
            self.asked = (u64::from_le_bytes(crate::secret::random()), now);
            let q = ask(self.game, self.asked.0);
            for p in PORTS {
                self.line.send((Ipv4Addr::LOCALHOST, p).into(), &q);
                if !self.local {
                    self.line.send((Ipv4Addr::BROADCAST, p).into(), &q);
                }
            }
            if let Some(d) = self.directory {
                self.line.send(d, &seek(self.nonce, &self.cookie, self.game));
                for at in self.games.iter().filter(|g| g.1.far).map(|g| *g.0) {
                    self.line.send(at, &q);
                }
            }
        }
        new || self.games.len() != old
    }
    fn put(&mut self, at: SocketAddr, f: Found) -> bool {
        // Derselbe Server antwortet auch auf seiner eigenen Adresse
        let twin = |(a, g): (&SocketAddr, &Found)| *a != at && g.info.key == f.info.key && !a.ip().is_loopback();
        if at.ip().is_loopback() && self.games.iter().any(twin) {
            return false;
        }
        if !at.ip().is_loopback() {
            self.games.retain(|a, g| !(a.ip().is_loopback() && g.info.key == f.info.key));
        }
        if self.games.len() >= MOST && !self.games.contains_key(&at) {
            return false;
        }
        let new = self.games.get(&at).is_none_or(|g| g.info != f.info || g.ping.is_some() != f.ping.is_some());
        self.games.insert(at, f);
        new
    }
}

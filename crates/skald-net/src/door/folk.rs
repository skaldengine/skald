//! Wen ein Server wiedererkennt. Jeder Spieler hat auf seinem Rechner einen Schlüssel, den er nie zeigt. Ein Server
//! bekommt nur, was daraus mit dem Schlüssel dieses Servers wird: Damit kommt niemand auf einem anderen herein, und zwei
//! Server können nicht herausfinden, dass sie denselben Menschen kennen. Auch das behält der Server nicht, nur eine Nummer.
use super::seat::home;
use crate::secret::{Key, mix, seal};
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    time::{SystemTime, UNIX_EPOCH},
};

/// Nummer eines Menschen auf einem Server
pub type Who = [u8; 16];

/// Was der Server mit dem Schlüssel `server` von `own` zu sehen bekommt
pub(super) fn shown(own: &Key, server: &Key) -> Key {
    mix(own, server)
}
fn who(shown: &Key, server: &Key) -> Who {
    seal(shown, b"person", &[server])
}
/// Unter dieser Nummer kennt der Server mit dem Schlüssel `server` den Menschen mit dem Schlüssel `own`
pub fn person(own: &Key, server: &Key) -> Who {
    who(&shown(own, server), server)
}
/// Der eigene Schlüssel des Soundsovielten vor demselben Bildschirm, ab 0
pub fn own_of(own: &Key, n: usize) -> Key {
    if n == 0 { *own } else { mix(own, &[n as u8; 32]) }
}
/// Wie lange jemand draußen bleibt und warum
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bar {
    /// Sekunden seit 1970, 0 = für immer
    pub until: u64,
    pub why: String,
}
impl Bar {
    pub fn holds(&self, now: u64) -> bool {
        self.until == 0 || self.until > now
    }
    fn text(&self) -> String {
        let why = if self.why.is_empty() { String::new() } else { format!(": {}", self.why) };
        format!("this server does not let you in{why}")
    }
}
#[derive(Default)]
pub struct Folk {
    /// Alle, die schon einmal da waren
    known: HashSet<Who>,
    barred: HashMap<Who, Bar>,
    /// Gesperrte Anschlüsse, auch sie nur als Nummern
    houses: HashMap<Who, HashMap<Who, Bar>>,
    /// Neue kommen nicht herein
    pub shut: bool,
}
pub fn today() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
/// Nummer eines Anschlusses, die nur ausrechnet, wer den geheimen Schlüssel des Servers hat. Sie steht auf seiner Platte,
/// die Adresse nicht
pub fn house(ip: IpAddr, private: &Key) -> Who {
    seal(private, b"house", &[home(ip).to_string().as_bytes()])
}
impl Folk {
    pub fn know(&mut self, who: Who) {
        self.known.insert(who);
    }
    /// Draußen bleiben, bis `Bar` abläuft. `houses`: seine Anschlüsse
    pub fn bar(&mut self, who: Who, houses: &[Who], bar: Bar) {
        for h in houses {
            self.houses.entry(*h).or_default().insert(who, bar.clone());
        }
        self.barred.insert(who, bar);
    }
    pub fn pardon(&mut self, who: &Who) {
        self.barred.remove(who);
        self.houses.retain(|_, all| {
            all.remove(who);
            !all.is_empty()
        });
    }
    /// Kommt jemand herein? Sonst der Grund
    pub(super) fn admit(&self, shown: &[u8], house: Option<Who>, server: &Key) -> Result<Who, String> {
        let shown = <Key>::try_from(shown).map_err(|_| "this server needs the key of the player, and none was sent")?;
        let who = who(&shown, server);
        let now = today();
        let by_house = house.and_then(|h| self.houses.get(&h)).into_iter().flat_map(HashMap::values);
        if let Some(b) = self.barred.get(&who).into_iter().chain(by_house).find(|b| b.holds(now)) {
            return Err(b.text());
        }
        if self.shut && !self.known.contains(&who) {
            return Err("this world is locked: only people who have been here before may join".into());
        }
        Ok(who)
    }
}

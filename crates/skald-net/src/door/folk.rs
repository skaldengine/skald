use super::seat::home;
use crate::secret::{Key, mix, seal};
use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    time::{SystemTime, UNIX_EPOCH},
};

pub type Who = [u8; 16];

pub(super) fn shown(own: &Key, server: &Key) -> Key {
    mix(own, server)
}
fn who(shown: &Key, server: &Key) -> Who {
    seal(shown, b"person", &[server])
}
pub fn person(own: &Key, server: &Key) -> Who {
    who(&shown(own, server), server)
}
pub fn own_of(own: &Key, n: usize) -> Key {
    if n == 0 { *own } else { mix(own, &[n as u8; 32]) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bar {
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
    known: HashSet<Who>,
    barred: HashMap<Who, Bar>,
    houses: HashMap<Who, HashMap<Who, Bar>>,
    pub shut: bool,
}
pub fn today() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
pub fn house(ip: IpAddr, private: &Key) -> Who {
    seal(private, b"house", &[home(ip).to_string().as_bytes()])
}
impl Folk {
    pub fn know(&mut self, who: Who) {
        self.known.insert(who);
    }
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

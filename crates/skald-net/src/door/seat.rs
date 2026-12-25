use super::Who;
use crate::{conn::Conn, line::Time};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr, SocketAddr},
};

pub(super) struct Seat {
    pub name: String,
    pub note: String,
    pub secret: [u8; 16],
    pub line: Option<(SocketAddr, Conn)>,
    pub local: bool,
    pub who: Option<Who>,
    pub home: Option<IpAddr>,
    pub bot: bool,
    pub gone: Time,
    pub strikes: f32,
    pub flood: (Time, u32),
}
const FLOOD: u32 = 500;
impl Seat {
    pub fn receive(&mut self, data: &[u8], now: Time) -> bool {
        let second = now / crate::line::SEC;
        if self.flood.0 != second {
            self.flood = (second, 0);
        }
        if self.flood.1 >= FLOOD {
            return true;
        }
        let ok = self.line.as_mut().is_some_and(|(_, c)| c.receive(data, now));
        self.flood.1 += ok as u32;
        ok
    }
}
pub(crate) fn home(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v) if !v.is_loopback() => Ipv6Addr::from_bits(v.to_bits() & !(u64::MAX as u128)).into(),
        v => v,
    }
}
#[derive(Default)]
pub(crate) struct Gate {
    second: Time,
    all: u32,
    each: HashMap<IpAddr, u32>,
}
impl Gate {
    pub fn pass(&mut self, from: SocketAddr, now: Time, each: u32, all: u32) -> bool {
        let second = now / crate::line::SEC;
        if self.second != second {
            (self.second, self.all) = (second, 0);
            self.each.clear();
        }
        if self.all >= all {
            return false;
        }
        let n = self.each.entry(home(from.ip())).or_default();
        *n += 1;
        let ok = *n <= each;
        self.all += ok as u32;
        ok
    }
}
#[derive(Default)]
pub(super) struct Bans(HashMap<IpAddr, Time>);
impl Bans {
    const MOST: usize = 4096;
    pub fn add(&mut self, ip: IpAddr, until: Time) {
        if self.0.len() >= Self::MOST
            && let Some(k) = self.0.iter().min_by_key(|b| *b.1).map(|b| *b.0)
        {
            self.0.remove(&k);
        }
        self.0.insert(home(ip), until);
    }
    pub fn holds(&mut self, ip: IpAddr, now: Time) -> bool {
        let ip = home(ip);
        self.0.get(&ip).is_some_and(|t| *t > now) || {
            self.0.remove(&ip);
            false
        }
    }
    pub fn lift(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::SEC;
    fn at(k: u32) -> SocketAddr {
        SocketAddr::from((std::net::Ipv4Addr::from_bits(k), 1))
    }
    #[test]
    fn one_address_cannot_use_up_the_gate_for_all() {
        let mut g = Gate::default();
        assert_eq!((0..1000).filter(|_| g.pass(at(1), 0, 5, 20)).count(), 5);
        assert_eq!((2..1000).filter(|k| g.pass(at(*k), 0, 5, 20)).count(), 15);
        assert!(g.pass(at(1), SEC, 5, 20));
        let v6 = |t: &str| home(t.parse().unwrap());
        assert_eq!(v6("2001:db8::1"), v6("2001:db8::ffff:1"));
        assert_eq!(v6("::ffff:10.0.0.1"), v6("10.0.0.1"));
    }
    #[test]
    fn a_ban_ends_and_the_list_stays_short() {
        let mut b = Bans::default();
        (0..5000).for_each(|k| b.add(at(k).ip(), SEC + k as Time));
        assert!(b.0.len() == Bans::MOST && !b.holds(at(1).ip(), 0) && b.holds(at(4999).ip(), SEC));
        assert!(!b.holds(at(4999).ip(), 2 * SEC) && b.0.len() == Bans::MOST - 1);
    }
}

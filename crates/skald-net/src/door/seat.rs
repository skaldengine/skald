//! Ein Platz: bleibt eine Weile frei gehalten, wenn die Leitung abreißt.
use super::Who;
use crate::{conn::Conn, line::Time};
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv6Addr, SocketAddr},
};

pub(super) struct Seat {
    pub name: String,
    /// Aus der Eintrittskarte
    pub note: String,
    /// Wer ihn kennt, bekommt den Platz zurück
    pub secret: [u8; 16],
    /// `None`: hier am Rechner, oder die Leitung ist gerade weg
    pub line: Option<(SocketAddr, Conn)>,
    pub local: bool,
    /// Wer da sitzt, wenn der Server Leute wiedererkennt
    pub who: Option<Who>,
    /// Woher er kam, auch wenn die Leitung gerade weg ist
    pub home: Option<IpAddr>,
    /// Lenkt ein Skript. Er macht Platz, wenn sonst keiner mehr frei ist
    pub bot: bool,
    pub gone: Time,
    /// Verstöße, klingen mit der Zeit ab
    pub strikes: f32,
    /// Echte Pakete in dieser Sekunde. Gefälschte zählen nicht, sonst könnte jeder ihn damit aussperren
    pub flood: (Time, u32),
}
/// Mehr Pakete in einer Sekunde liest der Server von niemandem
const FLOOD: u32 = 500;
impl Seat {
    /// Ein Paket von seiner Adresse. `true`: Es war wirklich von ihm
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
/// Wer dieselbe hat, gilt als einer. Bei IPv6 bekommt jeder Anschluss ein ganzes /64
pub(crate) fn home(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v) if !v.is_loopback() => Ipv6Addr::from_bits(v.to_bits() & !(u64::MAX as u128)).into(),
        v => v,
    }
}
/// Zählt Anfragen je Adresse und insgesamt. Vergisst jede Sekunde alles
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
        // Wer zu viel fragt, nimmt den anderen nichts weg
        self.all += ok as u32;
        ok
    }
}
/// Adressen, die nicht mehr hereindürfen
#[derive(Default)]
pub(super) struct Bans(HashMap<IpAddr, Time>);
impl Bans {
    /// Mehr merkt sich der Server nicht. Dann verfällt, was als Nächstes ohnehin verfiele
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

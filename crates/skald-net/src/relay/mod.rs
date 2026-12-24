//! Zusammen spielen durch zwei Router, die niemanden hereinlassen. Alle melden sich bei einem Vermittler, den jeder
//! selbst betreiben kann (`skald net relay`), und finden sich dort in einem Raum mit einem kurzen Code. Der Vermittler
//! reicht Pakete weiter, die er nicht lesen kann, und stellt je zwei einander vor: Kommen ihre Pakete auch ohne ihn
//! durch, gehen sie ab da geradeaus.
//!
//! Alles darüber merkt davon nichts: [`Bridge`] ist ein [`crate::line::Line`] wie jeder andere. Wer im Raum sitzt, hat dort eine
//! Adresse aus 240.0.0.0/8, die es im Netz nicht gibt. Sie ist für alle dieselbe und bleibt, wenn der Weg wechselt.
mod bridge;
mod code;
mod desk;
mod path;
mod post;
mod room;
#[cfg(test)]
mod tests;

pub use bridge::Bridge;
pub use code::Code;
pub use desk::{Limits, Relay};

use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};

pub const PORT: u16 = 7459;
/// „Der Gastgeber dieses Raums“, solange niemand weiß, wo er sitzt
pub const HOST: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(240, 1, 0, 0), 1));

/// Ein Platz im Raum. Wer aus demselben Haus kommt, hat dieselbe erste Zahl: Daran erkennt ein Gastgeber auch hier, wen
/// er hinausgeworfen hat
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Chair {
    house: u16,
    number: u16,
}
impl Chair {
    fn addr(self) -> SocketAddr {
        let [a, b] = self.house.to_be_bytes();
        SocketAddr::from(([240, 0, a, b], self.number))
    }
    fn of(a: SocketAddr) -> Option<Self> {
        let IpAddr::V4(ip) = a.ip() else { return None };
        let [240, 0, b, c] = ip.octets() else { return None };
        Some(Self { house: u16::from_be_bytes([b, c]), number: a.port() })
    }
}
/// Eine Adresse, die es nur in einem Raum gibt
pub fn is_inside(a: SocketAddr) -> bool {
    matches!(a.ip(), IpAddr::V4(ip) if ip.octets()[0] == 240)
}

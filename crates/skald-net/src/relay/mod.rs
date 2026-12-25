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
pub const HOST: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(240, 1, 0, 0), 1));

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
pub fn is_inside(a: SocketAddr) -> bool {
    matches!(a.ip(), IpAddr::V4(ip) if ip.octets()[0] == 240)
}

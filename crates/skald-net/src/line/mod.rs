//! Der Weg der Pakete: echtes UDP oder eine gerechnete schlechte Leitung. Alles darüber kennt nur [`Line`] und bekommt
//! die Zeit gesagt, deshalb läuft eine Prüfung schneller als die Uhr und jedes Mal gleich.
mod dice;
mod sim;
#[cfg(feature = "udp")]
mod udp;

pub use dice::Dice;
pub use sim::{Air, Quality, Wire};
#[cfg(feature = "udp")]
pub use udp::Udp;

use crate::relay::Bridge;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};

/// Zeit in Mikrosekunden seit irgendeinem Anfang
pub type Time = u64;
pub const MS: Time = 1000;
pub const SEC: Time = 1_000_000;
/// Größtes Paket. Passt durch jede übliche Leitung, ohne zerlegt zu werden
pub const MTU: usize = 1200;
/// Mit den Köpfen von IP und UDP ist jedes Paket so viel größer
pub const HEAD: usize = 28;

/// Adresse dieses Rechners im örtlichen Netz. Verschickt nichts, das Betriebssystem sucht nur den Weg heraus
pub fn own_ip() -> Option<IpAddr> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // 192.0.2.0/24 ist für Beispiele reserviert
    s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    s.local_addr().ok().map(|a| a.ip()).filter(|i| !i.is_unspecified())
}

pub trait Line {
    fn send(&mut self, to: SocketAddr, data: &[u8]);
    /// Das nächste Paket, das schon da ist
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)>;
    /// Eigener Anschluss, falls es einen echten gibt
    fn port(&self) -> Option<u16> {
        None
    }
    /// Einmal je Bild, für Wege, die von sich aus etwas zu tun haben
    fn tend(&mut self, _now: Time) {}
    /// Ein zweiter Anschluss dieses Rechners, der dorthin führt, wohin auch dieser führt
    fn beside(&self, line: Box<dyn Line>) -> Box<dyn Line> {
        line
    }
    /// Der Raum bei einem Vermittler, durch den dieser Weg führt
    fn room(&mut self) -> Option<&mut Bridge> {
        None
    }
}

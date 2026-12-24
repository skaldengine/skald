//! Der Weg der Pakete: echtes UDP oder eine gerechnete schlechte Leitung. Alles darüber kennt nur [`Line`] und bekommt
//! die Zeit gesagt, deshalb läuft eine Prüfung schneller als die Uhr und jedes Mal gleich.
mod dice;
mod sim;
mod udp;

pub use dice::Dice;
pub use sim::{Air, Quality, Wire};
pub use udp::Udp;

use crate::relay::Bridge;
use std::net::SocketAddr;

/// Zeit in Mikrosekunden seit irgendeinem Anfang
pub type Time = u64;
pub const MS: Time = 1000;
pub const SEC: Time = 1_000_000;
/// Größtes Paket. Passt durch jede übliche Leitung, ohne zerlegt zu werden
pub const MTU: usize = 1200;
/// Mit den Köpfen von IP und UDP ist jedes Paket so viel größer
pub const HEAD: usize = 28;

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

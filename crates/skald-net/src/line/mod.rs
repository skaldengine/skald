mod dice;
mod sim;
mod udp;

pub use dice::Dice;
pub use sim::{Air, Quality, Wire};
pub use udp::Udp;

use crate::relay::Bridge;
use std::net::SocketAddr;

pub type Time = u64;
pub const MS: Time = 1000;
pub const SEC: Time = 1_000_000;
pub const MTU: usize = 1200;
pub const HEAD: usize = 28;

pub trait Line {
    fn send(&mut self, to: SocketAddr, data: &[u8]);
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)>;
    fn port(&self) -> Option<u16> {
        None
    }
    fn tend(&mut self, _now: Time) {}
    fn beside(&self, line: Box<dyn Line>) -> Box<dyn Line> {
        line
    }
    fn room(&mut self) -> Option<&mut Bridge> {
        None
    }
}

//! Wer weitermacht, wenn der Server geht.
use skald_net::{
    bits::{Bad, Got, Reader, Writer},
    directory::{read_addr, write_addr},
    secret::Key,
};
use std::net::SocketAddr;

/// Der Nachfolger, so wie ihn alle kennen
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heir {
    pub seat: usize,
    pub at: SocketAddr,
    pub key: Key,
}
impl Heir {
    pub(super) fn write(&self, w: &mut Writer) {
        w.put(self.seat as u32, 6);
        write_addr(w, self.at);
        w.bytes(&self.key);
    }
    pub(super) fn read(r: &mut Reader) -> Got<Self> {
        Ok(Self { seat: r.get(6)? as usize, at: read_addr(r)?, key: key(r)? })
    }
}
/// Jemand, der dann zu ihm kommt. Mit dem Geheimnis bekommt er seinen Platz wieder
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peer {
    pub seat: usize,
    pub secret: [u8; 16],
    pub at: SocketAddr,
}
impl Peer {
    pub(super) fn write(&self, w: &mut Writer) {
        w.put(self.seat as u32, 6);
        w.bytes(&self.secret);
        write_addr(w, self.at);
    }
    pub(super) fn read(r: &mut Reader) -> Got<Self> {
        let (seat, secret) = (r.get(6)? as usize, r.bytes(16)?.try_into().map_err(|_| Bad("secret"))?);
        Ok(Self { seat, secret, at: read_addr(r)? })
    }
}
pub(super) fn key(r: &mut Reader) -> Got<Key> {
    r.bytes(32)?.try_into().map_err(|_| Bad("key"))
}

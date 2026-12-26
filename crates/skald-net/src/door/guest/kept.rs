use super::Guest;
use crate::secret::{Key, handed};
use std::net::SocketAddr;

impl Guest {
    pub(super) fn heir(&self) -> Option<(SocketAddr, Key)> {
        self.wish.heir.filter(|_| self.seat.is_some() && self.conn.is_none())
    }
    pub(super) fn follow(&mut self, to: SocketAddr, key: Key) {
        if let Ok(b) = <[u8; 16]>::try_from(&self.back[..]) {
            self.back = handed(&b, &key).to_vec();
        }
        (self.wish.to, self.wish.key) = (to, Some(key));
    }
    pub fn who(&self) -> Option<[u8; 16]> {
        Some(super::super::folk::person(&self.wish.own?, &self.wish.key?))
    }
    pub fn memory(&self) -> Option<(Key, [u8; 16])> {
        Some((self.wish.key.filter(|_| self.seat.is_some())?, self.back[..].try_into().ok()?))
    }
}

use super::Guest;
use crate::secret::{Key, handed};
use std::net::SocketAddr;

impl Guest {
    /// Der Nachfolger, solange er gefragt ist: Es gab einen Platz, und die Leitung ist weg
    pub(super) fn heir(&self) -> Option<(SocketAddr, Key)> {
        self.wish.heir.filter(|_| self.seat.is_some() && self.conn.is_none())
    }
    pub(super) fn follow(&mut self, to: SocketAddr, key: Key) {
        if let Ok(b) = <[u8; 16]>::try_from(&self.back[..]) {
            self.back = handed(&b, &key).to_vec();
        }
        (self.wish.to, self.wish.key) = (to, Some(key));
    }
    /// Unter dieser Nummer kennt ihn ein Server mit einer bleibenden Welt
    pub fn who(&self) -> Option<[u8; 16]> {
        Some(super::super::folk::person(&self.wish.own?, &self.wish.key?))
    }
    /// Schlüssel des Servers und Geheimnis des Platzes, für [`Wish::known`]
    pub fn memory(&self) -> Option<(Key, [u8; 16])> {
        Some((self.wish.key.filter(|_| self.seat.is_some())?, self.back[..].try_into().ok()?))
    }
}

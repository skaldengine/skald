//! Was ein Gast will: wohin, als wer, und was er dafür vorzeigt.
use super::Pack;
use crate::{line::Time, secret::Key};
use std::net::SocketAddr;

/// Wohin und als wer
#[derive(Clone)]
pub struct Wish {
    pub to: SocketAddr,
    /// Schlüssel des Servers, falls man ihn kennt. Sonst gilt der, der sich zuerst meldet
    pub key: Option<Key>,
    pub password: Key,
    pub game: u64,
    pub version: u64,
    pub packs: Vec<Pack>,
    pub name: String,
    pub token: String,
    /// Bytes je Sekunde zum Server
    pub rate: f64,
    pub grace: Time,
    /// Verzeichnis, das den Server bitten kann, von sich aus zu winken
    pub meet: Option<SocketAddr>,
    /// Nur zusehen
    pub watch: bool,
    /// Plätze von früher: Schlüssel des Servers und Geheimnis des Platzes. Damit kommt auch zurück, wer sein Programm
    /// neu startet
    pub known: Vec<(Key, [u8; 16])>,
    /// Wer weitermacht, wenn der Server verschwindet: Adresse und Schlüssel
    pub heir: Option<(SocketAddr, Key)>,
    /// Der eigene Schlüssel. Er verlässt den Rechner nie: Jeder Server, der fragt, bekommt davon etwas anderes zu sehen
    pub own: Option<Key>,
    /// Aus dem Code des Raums, durch den der Weg führt
    pub room: Option<Key>,
}

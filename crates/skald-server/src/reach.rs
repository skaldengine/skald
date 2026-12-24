//! Adressen: was man anderen schickt, und wo ein Verzeichnis steht.
use skald_core::net::Net;
use skald_net::directory;
use std::net::{SocketAddr, ToSocketAddrs};

/// Text zum Verschicken
pub fn invitation(n: &mut Net, local: bool) -> String {
    let t = n.invite().unwrap_or_default();
    match t.split_once(':') {
        Some((_, rest)) if local && !t.contains('@') => format!("127.0.0.1:{rest}"),
        _ => t,
    }
}
/// Adresse eines Verzeichnisses
pub fn place(d: &str) -> Option<SocketAddr> {
    let full = if d.contains(':') { d.to_string() } else { format!("{d}:{}", directory::PORT) };
    full.to_socket_addrs().ok()?.find(SocketAddr::is_ipv4)
}

//! Echtes UDP, ohne zu warten.
use super::Line;
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
};

pub struct Udp(UdpSocket);
impl Udp {
    /// `port` 0: irgendeiner. `local`: nur für diesen Rechner, dann fragt auch keine Firewall
    pub fn open(port: u16, local: bool) -> io::Result<Self> {
        let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        // Ein Ruckler des Spiels darf keine Pakete kosten
        let _ = s.set_recv_buffer_size(4 << 20);
        let _ = s.set_send_buffer_size(1 << 20);
        let ip = if local { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };
        s.bind(&SocketAddr::from((ip, port)).into())?;
        s.set_nonblocking(true)?;
        if !local {
            s.set_broadcast(true)?;
        }
        Ok(Self(s.into()))
    }
    pub fn addr(&self) -> io::Result<SocketAddr> {
        self.0.local_addr()
    }
    /// Adresse dieses Rechners im örtlichen Netz. Verschickt nichts, das Betriebssystem sucht nur den Weg heraus
    pub fn own_ip() -> Option<IpAddr> {
        let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
        // 192.0.2.0/24 ist für Beispiele reserviert
        s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
        s.local_addr().ok().map(|a| a.ip()).filter(|i| !i.is_unspecified())
    }
}
impl Line for Udp {
    fn send(&mut self, to: SocketAddr, data: &[u8]) {
        // Geht es nicht, gilt das Paket als verloren. Damit kommt alles darüber zurecht
        let _ = self.0.send_to(data, to);
    }
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)> {
        // Windows meldet hier auch, dass ein früheres Paket niemanden erreicht hat. Das ist kein Fehler dieses Sockets
        for _ in 0..64 {
            match self.0.recv_from(buf) {
                Ok(r) => return Some(r),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return None,
                Err(_) => {}
            }
        }
        None
    }
    fn port(&self) -> Option<u16> {
        self.addr().ok().map(|a| a.port())
    }
}

use super::Line;
use socket2::{Domain, Protocol, Socket, Type};
use std::{
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
};

pub struct Udp(UdpSocket);
impl Udp {
    pub fn open(port: u16, local: bool) -> io::Result<Self> {
        let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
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
    pub fn own_ip() -> Option<IpAddr> {
        let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
        s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
        s.local_addr().ok().map(|a| a.ip()).filter(|i| !i.is_unspecified())
    }
}
impl Line for Udp {
    fn send(&mut self, to: SocketAddr, data: &[u8]) {
        let _ = self.0.send_to(data, to);
    }
    fn recv(&mut self, buf: &mut [u8]) -> Option<(usize, SocketAddr)> {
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

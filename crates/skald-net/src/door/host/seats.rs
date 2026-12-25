use super::{
    super::{Who, house, seat::Seat, tidy},
    Host, News,
};
use crate::{
    conn::Conn,
    line::Time,
    relay::is_inside,
    secret::{random, same},
};
use std::net::SocketAddr;

impl Host {
    pub fn sit(&mut self, name: &str) -> Option<usize> {
        let k = self.free()?;
        self.seats[k] = Some(seat(tidy(name), String::new(), None, true));
        Some(k)
    }
    pub fn sit_at(&mut self, k: usize, name: &str, bot: bool) -> bool {
        let Some(s) = self.seats.get_mut(k).filter(|s| s.is_none() && k < self.rules.players) else { return false };
        *s = Some(Seat { bot, ..seat(tidy(name), String::new(), None, true) });
        true
    }
    fn free(&self) -> Option<usize> {
        self.seats.iter().take(self.rules.players).position(Option::is_none)
    }
    pub fn size(&self) -> usize {
        self.seats.len()
    }
    pub fn reserve(&mut self, k: usize, name: &str, secret: [u8; 16], now: Time) {
        if let Some(s) = self.seats.get_mut(k).filter(|s| s.is_none()) {
            *s = Some(Seat { secret, gone: now, ..seat(tidy(name), String::new(), None, false) });
        }
    }
    pub fn guests(&self) -> impl Iterator<Item = (usize, [u8; 16], SocketAddr)> + '_ {
        let all = self.seats.iter().enumerate();
        all.filter_map(|(k, s)| s.as_ref().and_then(|s| Some((k, s.secret, s.line.as_ref()?.0))))
    }
    pub fn holder(&self, secret: &[u8; 16]) -> Option<usize> {
        self.seats.iter().position(|s| s.as_ref().is_some_and(|s| !s.local && same(&s.secret, secret)))
    }
    pub fn who(&self, k: usize) -> Option<Who> {
        self.seats.get(k)?.as_ref()?.who
    }
    pub fn house(&self, k: usize) -> Option<Who> {
        let ip = self.seats.get(k)?.as_ref()?.home.filter(|ip| !ip.is_loopback())?;
        let room = self.seats[k].as_ref()?.line.as_ref().is_some_and(|l| is_inside(l.0));
        (!room).then(|| house(ip, &self.rules.pair.private))
    }
    pub(super) fn room(&mut self, watch: bool) -> Option<usize> {
        if watch {
            return self.rules.watchers.clone().find(|k| self.seats[*k].is_none());
        }
        if let Some(k) = self.free() {
            return Some(k);
        }
        let k = self.seats.iter().rposition(|s| s.as_ref().is_some_and(|s| s.bot))?;
        self.seats[k] = None;
        self.news.push(News::Left { seat: k, why: "made room".into() });
        Some(k)
    }
    pub fn conn(&mut self, k: usize) -> Option<&mut Conn> {
        self.seats.get_mut(k)?.as_mut()?.line.as_mut().map(|l| &mut l.1)
    }
    pub fn name(&self, k: usize) -> Option<&str> {
        self.seats.get(k)?.as_ref().map(|s| &s.name[..])
    }
    pub fn note(&self, k: usize) -> Option<&str> {
        self.seats.get(k)?.as_ref().map(|s| &s.note[..])
    }
    pub fn taken(&self) -> impl Iterator<Item = usize> + '_ {
        self.seats.iter().enumerate().filter(|s| s.1.is_some()).map(|s| s.0)
    }
}
pub(super) fn seat(name: String, note: String, line: Option<(SocketAddr, Conn)>, local: bool) -> Seat {
    let secret = random();
    Seat { name, note, secret, line, local, who: None, home: None, bot: false, gone: 0, strikes: 0.0, flood: (0, 0) }
}

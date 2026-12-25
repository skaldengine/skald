//! Fremde vor der Tür: erst der Keks, dann der Handschlag, dann ein Platz.
use super::{
    super::seat::home,
    super::{
        Pass, Who,
        greet::{ACCEPT, COOKIE, Knock, No, REFUSE, VERSION, head, read_knock},
        house, packs, tidy,
    },
    Host, News, PENDING, Pending,
    seats::seat,
};
use crate::{
    bits::{Reader, Writer},
    conn::{CONTROL, Conn},
    line::{Line, SEC, Time},
    relay::is_inside,
    secret::{begin, mix, random, same, seal},
};
use std::net::SocketAddr;

impl Host {
    pub(super) fn knock(&mut self, data: &[u8], from: SocketAddr, line: &mut dyn Line, now: Time) -> Option<()> {
        let k = read_knock(data).ok()?;
        let turn = now / (20 * SEC);
        let known = [turn, turn.saturating_sub(1)].iter().any(|t| same(&k.cookie, &self.cookie(from, k.nonce, *t)));
        // Zwei Zähler: Wer unter fremden Adressen klopft, versperrt niemandem die Tür, der seine schon bewiesen hat
        let gate = if known { &mut self.proven } else { &mut self.knocks };
        if !gate.pass(from, now, if known { 20 } else { 60 }, if known { 200 } else { 20_000 }) {
            return None;
        }
        let no = |line: &mut dyn Line, n: No| {
            let mut w = head(REFUSE, k.nonce);
            w.put(n as u32, 8);
            line.send(from, &w.done());
        };
        if k.version != VERSION {
            no(line, No::Version);
            return None;
        }
        if k.game != self.rules.game {
            no(line, No::Game);
            return None;
        }
        if !known {
            let mut w = head(COOKIE, k.nonce);
            w.bytes(&self.cookie(from, k.nonce, turn));
            line.send(from, &w.done());
            return None;
        }
        // Ab hier stimmt die Adresse
        if let Some(p) = self.pending.iter().find(|p| p.from == from && p.nonce == k.nonce) {
            line.send(from, &p.reply);
            return None;
        }
        if self.bans.holds(from.ip(), now) {
            no(line, No::Banned);
            return None;
        }
        self.make_way(from);
        self.accept(&k, from, line, now)
    }
    /// Vor der Tür ist wenig Platz. Es geht, wer am längsten schweigt, von der Adresse, die am meisten davon belegt
    fn make_way(&mut self, from: SocketAddr) {
        let count = |ip| self.pending.iter().filter(|p| home(p.from.ip()) == ip).count();
        let (own, all) = (home(from.ip()), self.pending.len());
        let whose = if count(own) >= PENDING / 3 {
            Some(own)
        } else if all >= PENDING {
            self.pending.iter().map(|p| home(p.from.ip())).max_by_key(|ip| count(*ip))
        } else {
            None
        };
        let Some(ip) = whose else { return };
        let mine = self.pending.iter().enumerate().filter(|p| home(p.1.from.ip()) == ip);
        if let Some(k) = mine.min_by_key(|p| p.1.since).map(|p| p.0) {
            self.pending.remove(k);
        }
    }
    fn cookie(&self, from: SocketAddr, nonce: u64, turn: u64) -> [u8; 16] {
        seal(&self.cookies, b"cookie", &[from.to_string().as_bytes(), &nonce.to_le_bytes(), &turn.to_le_bytes()])
    }
    fn accept(&mut self, k: &Knock, from: SocketAddr, line: &mut dyn Line, now: Time) -> Option<()> {
        // Wer durch den Raum kommt, muss auch dessen Code kennen
        let room = self.inside.filter(|_| is_inside(from));
        let psk = room.map_or(self.rules.password, |r| mix(&self.rules.password, &r));
        let mut n = begin(&k.game.to_le_bytes(), &psk, Some(&self.rules.pair)).ok()?;
        let mut b = [0; 512];
        n.read_message(&k.noise, &mut b).ok()?;
        // Ob er wissen will, wer da kommt
        let len = n.write_message(&[self.folk.is_some() as u8], &mut b).ok()?;
        let mut w = head(ACCEPT, k.nonce);
        w.blob(&b[..len]);
        let reply = w.done();
        line.send(from, &reply);
        let conn = Conn::new(n.into_stateless_transport_mode().ok()?, now, self.rules.rate);
        self.pending.push(Pending { from, nonce: k.nonce, reply, conn, since: now });
        Some(())
    }
    /// Der Erste Satz: wer er ist und was er weiß
    pub(super) fn enter(&mut self, mut p: Pending, m: &[u8], now: Time) {
        let answer = (|| -> Result<(usize, bool, Option<Who>), String> {
            let odd = |_| "the greeting is damaged".to_string();
            let mut r = Reader::new(m);
            let version = r.long().map_err(odd)?;
            let name = tidy(&r.text(super::super::NAME).map_err(odd)?);
            let token = r.text(600).map_err(odd)?;
            let back: Vec<u8> = r.blob(16).map_err(odd)?;
            let watch = r.bit().map_err(odd)?;
            let own: Vec<u8> = r.blob(32).map_err(odd)?;
            let brought = packs::read(&mut r).map_err(odd)?;
            let other = packs::differ(&brought, &self.rules.packs);
            if self.rules.version != 0 && (version != self.rules.version || other.is_some()) {
                let own = || "the files of the game differ: both sides need the same version".into();
                return Err(other.unwrap_or_else(own));
            }
            let ip = home(p.from.ip());
            let public = &self.rules.pair.public;
            let house = (!ip.is_loopback() && !is_inside(p.from)).then(|| house(ip, &self.rules.pair.private));
            let who = self.folk.as_ref().map(|f| f.admit(&own, house, public)).transpose()?;
            if let Ok(b) = <[u8; 16]>::try_from(back)
                && let Some(k) = self.seats.iter().position(|s| s.as_ref().is_some_and(|s| same(&s.secret, &b)))
            {
                return Ok((k, true, who));
            }
            // Derselbe Mensch an einem anderen Rechner: Er bekommt seinen Platz, das Geheimnis von früher gilt nicht mehr
            if who.is_some()
                && let Some(k) = self.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.who == who && !s.local))
            {
                self.seats[k].iter_mut().for_each(|s| s.secret = random());
                return Ok((k, true, who));
            }
            let each = self.rules.per_address;
            if each > 0
                && !ip.is_loopback()
                && self.seats.iter().flatten().filter(|s| s.home == Some(ip)).count() >= each
            {
                return Err(No::text(No::Crowd as u32).into());
            }
            let pass = self.check_pass(&token)?;
            if watch && self.rules.watchers.is_empty() {
                return Err("this server lets nobody watch".into());
            }
            let k = self.room(watch).ok_or(No::text(No::Full as u32))?;
            // Erst jetzt ist sie verbraucht: Wer vor vollen Plätzen steht, darf es damit noch einmal versuchen
            self.used.extend(pass.iter().map(|p| (p.once, p.until)));
            let (name, note) = pass.map_or((name, String::new()), |p| (tidy(&p.name), p.note));
            self.seats[k] = Some(seat(name, note, None, false));
            Ok((k, false, who))
        })();
        let (k, again, who) = match answer {
            Ok(a) => a,
            Err(why) => {
                p.conn.close(&why);
                // Bleibt nur, bis der Abschied draußen ist
                self.pending.push(Pending { since: 0, ..p });
                return;
            }
        };
        let Some(s) = &mut self.seats[k] else { return };
        if let Some((old, mut c)) = s.line.take() {
            self.at.remove(&old);
            // Er sucht nicht weiter, sonst nähmen sich beide den Platz abwechselnd weg
            c.close("you joined this game from somewhere else");
            self.leaving.push((old, c));
        }
        s.who = who;
        let mut w = Writer::new();
        w.put(k as u32, 8);
        w.bytes(&s.secret);
        w.bit(again);
        p.conn.write(CONTROL, &w.done());
        s.home = Some(home(p.from.ip()));
        s.line = Some((p.from, p.conn));
        self.at.insert(p.from, k);
        (s.gone, s.strikes) = (now, 0.0);
        self.news.push(News::Joined { seat: k, again });
    }
    fn check_pass(&mut self, token: &str) -> Result<Option<Pass>, String> {
        let Some(key) = &self.rules.tokens else { return Ok(None) };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        self.used.retain(|_, until| *until > now);
        let p = Pass::read(token, key, now).ok_or("this server needs a valid token")?;
        if self.used.contains_key(&p.once) {
            return Err("this token was already used".into());
        }
        Ok(Some(p))
    }
}

//! Pakete packen, verschicken, annehmen und bestätigen.
use super::{
    BEAT, CONTROL, Conn, DATA, FIXED, STREAMS, Sent, TALK,
    frame::{Frame, PIECE, get, put},
};
use crate::{
    door::bare,
    line::{HEAD, Line, MS, MTU, Time},
    secret::TAG,
};
use std::net::SocketAddr;

/// So lange wartet eine Bestätigung darauf, dass ohnehin etwas zu senden ist
const LATER: Time = 20 * MS;
/// Pakete je Aufruf
const BURST: usize = 48;
/// Nachrichten je Strom und Aufruf. Eine leere kostet nur vier Bytes
const LETTERS: usize = 256;
/// So viel mehr als eine ganze Nachricht darf ungelesen liegen bleiben
const BEHIND: usize = 256 << 10;
/// Mehr ungelesene Karten hebt niemand auf
const CARDS: usize = 1024;
/// Vor dem Klartext: Art und Nummer
const FRONT: usize = 3;

impl Conn {
    /// Verlorenes feststellen, dann alles verschicken, was darf und muss
    pub fn flush(&mut self, line: &mut dyn Line, to: SocketAddr, now: Time) {
        self.miss(now);
        self.pace.refill(now);
        self.pace.judge(self.clock.waiting(), now);
        for _ in 0..BURST {
            if !self.packet(line, to, now) {
                break;
            }
        }
        if self.farewell.is_some() {
            self.byes += 1;
            for _ in 0..3 {
                self.packet(line, to, now);
            }
        }
    }
    /// Ein Paket. `false`: Es gab nichts zu sagen
    fn packet(&mut self, line: &mut dyn Line, to: SocketAddr, now: Time) -> bool {
        let mut body = Vec::with_capacity(MTU);
        self.acknowledge(&mut body, now);
        let bare = body.len();
        let (mut parts, mut tag) = (vec![], None);
        if let Some(why) = &self.farewell {
            put(&mut body, &Frame::Bye(why.as_bytes()));
        } else {
            let full = MTU - FRONT - TAG;
            // Kleine Sendungen teilen sich ein Paket, aber höchstens eine will von ihrem Schicksal hören
            while let Some(c) = self.queue.front() {
                if body.len() + 3 + c.data.len() > full || (c.tag.is_some() && tag.is_some()) {
                    break;
                }
                let Some(c) = self.queue.pop_front() else { break };
                if c.framed {
                    body.extend(&c.data)
                } else {
                    put(&mut body, &Frame::Card(&c.data))
                }
                tag = tag.or(c.tag);
            }
            if self.pace.may() {
                for s in [CONTROL, TALK].into_iter().chain(TALK + 1..STREAMS) {
                    while body.len() + PIECE + 1 < full
                        && let Some((at, d)) = self.outs[s].take(full - body.len() - PIECE)
                    {
                        put(&mut body, &Frame::Stream(s, at, &d));
                        parts.push((s, at, d.len()));
                    }
                }
            }
            let late = self.owe.is_some_and(|t| now.saturating_sub(t) >= LATER);
            if body.len() == bare {
                if now.saturating_sub(self.spoke) >= BEAT {
                    put(&mut body, &Frame::Ping);
                } else if !late {
                    return false;
                }
            }
        }
        let n = self.next;
        let mut out = vec![0; MTU + 64];
        out[0] = DATA;
        out[1..FRONT].copy_from_slice(&(n as u16).to_le_bytes());
        let (front, rest) = out.split_at_mut(FRONT);
        let Ok(len) = self.noise.write_message_with_additional_data(n, front, &body, rest) else { return false };
        let size = FRONT + len;
        debug_assert!(size <= MTU, "{size}");
        line.send(to, &out[..size]);
        self.next += 1;
        (self.spoke, self.owe) = (now, None);
        self.pace.spend(size + HEAD);
        self.tally.sent += 1;
        self.tally.sent_bytes += (size + HEAD) as u64;
        if body.len() > bare {
            self.sent.push_back(Sent { n, at: now, size: size + HEAD, parts, tag });
        }
        body.len() > bare && self.farewell.is_none()
    }
    /// Was zuletzt ankam: neueste Nummer, die 32 davor, und wie lange das her ist
    fn acknowledge(&self, body: &mut Vec<u8>, now: Time) {
        let r = self.seen.report();
        body.push(r.is_some() as u8);
        if let Some((n, bits)) = r {
            body.extend(n.to_le_bytes());
            body.extend(bits.to_le_bytes());
            body.push((now.saturating_sub(self.fresh) / MS).min(255) as u8);
        }
        debug_assert!(body.len() + FRONT + TAG <= FIXED);
    }
    /// Ein Paket annehmen. `false`: Es gehört nicht hierher und zählt nicht
    pub fn receive(&mut self, data: &[u8], now: Time) -> bool {
        let ok = self.open(data, now).is_some();
        if !ok {
            self.tally.bad += 1;
        }
        ok
    }
    fn open(&mut self, data: &[u8], now: Time) -> Option<()> {
        let (front, rest) = data.split_at_checked(FRONT)?;
        if data.len() > MTU || front[0] != DATA {
            return None;
        }
        let n = self.seen.full(u16::from_le_bytes([front[1], front[2]]))?;
        if !self.seen.is_new(n) {
            return None;
        }
        let mut plain = vec![0; rest.len()];
        let len = self.noise.read_message_with_additional_data(n, front, rest, &mut plain).ok()?;
        // Ab hier ist es wirklich von der anderen Seite
        if self.seen.add(n) {
            self.fresh = now;
        }
        self.heard = now;
        self.tally.got += 1;
        self.tally.got_bytes += (data.len() + HEAD) as u64;
        let mut b = &plain[..len];
        let (flag, r) = b.split_first()?;
        b = r;
        if *flag == 1 {
            let (a, r) = b.split_at_checked(7)?;
            b = r;
            let bits = u32::from_le_bytes([a[2], a[3], a[4], a[5]]);
            self.confirmed(u16::from_le_bytes([a[0], a[1]]), bits, a[6] as Time * MS, now);
        }
        if !b.is_empty() {
            self.owe.get_or_insert(now);
        }
        while !b.is_empty() {
            match get(&mut b)? {
                Frame::Stream(s, at, d) => self.ins[s].take(at, d)?,
                Frame::Card(d) if self.cards.len() < CARDS => self.cards.push(d.to_vec()),
                Frame::Part(id, k, n, d) if self.cards.len() < CARDS => {
                    self.cards.extend(self.parts.take(id, k, n, d));
                }
                Frame::Bye(d) => self.closed = Some(bare(&String::from_utf8_lossy(d)).chars().take(200).collect()),
                Frame::Card(_) | Frame::Part(..) | Frame::Ping => {}
            }
        }
        Some(())
    }
    /// Vollständige Nachrichten herausholen, höchstens `most` Bytes lang und nicht beliebig viele auf einmal: Der Rest
    /// kommt beim nächsten Mal. `false`: zu lang, oder es stauen sich zu viele
    pub fn read(&mut self, most: usize) -> bool {
        for (s, i) in self.ins.iter_mut().enumerate() {
            for _ in 0..LETTERS {
                match i.message(most) {
                    Ok(Some(m)) => self.letters.push((s, m)),
                    Ok(None) => break,
                    Err(()) => return false,
                }
            }
            if i.waiting() > most + BEHIND {
                return false;
            }
        }
        true
    }
    fn confirmed(&mut self, low: u16, bits: u32, delay: Time, now: Time) {
        let back = (self.next as u16).wrapping_sub(low) as u64;
        let Some(top) = self.next.checked_sub(back).filter(|t| *t < self.next) else { return };
        let is = |n: u64| n == top || (n < top && top - n <= 32 && bits >> (top - n - 1) & 1 == 1);
        let mut k = 0;
        while k < self.sent.len() && self.sent[k].n <= top {
            if !is(self.sent[k].n) {
                k += 1;
                continue;
            }
            let Some(s) = self.sent.remove(k) else { break };
            if s.n == top {
                self.clock.measure(now.saturating_sub(s.at).saturating_sub(delay), now);
            }
            self.pace.count(s.size, false);
            s.parts.iter().for_each(|(i, at, n)| self.outs[*i].arrived(*at, *n));
            if let Some(t) = s.tag {
                self.fated(t, true);
            }
        }
        self.best = self.best.max(top);
    }
    /// Was zu lange unbestätigt ist, gilt als verloren
    fn miss(&mut self, now: Time) {
        let mut k = 0;
        while k < self.sent.len() {
            let s = &self.sent[k];
            if now.saturating_sub(s.at) <= self.clock.patience(s.n < self.best) {
                k += 1;
                continue;
            }
            let Some(s) = self.sent.remove(k) else { break };
            self.pace.count(s.size, true);
            self.tally.lost += 1;
            s.parts.iter().for_each(|(i, at, n)| self.outs[*i].lost(*at, *n));
            if let Some(t) = s.tag {
                self.fated(t, false);
            }
        }
    }
}

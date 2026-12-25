//! Was Gäste schicken: Jeder kann sein Programm verändert haben, deshalb zählt nur, was erlaubt ist und nicht zu oft kommt.
use super::{
    super::{
        Deed, Net, Player,
        letters::{Letter, SAY, SORT, STATE, VOICE},
        mates::MATES,
        rules::From,
    },
    Seat,
};
use skald_net::{
    bits::Reader,
    conn::TALK,
    door::{News, clean},
    share::{Value, View, read_presses},
};

/// Weiter draußen steht keine Kamera, Meter
const FAR: i32 = 1_000_000;

impl Net {
    pub(super) fn news(&mut self, n: News) {
        let local = matches!(&n, News::Left { seat, .. } if self.is_local(*seat));
        let Some(s) = self.role.serve() else { return };
        match n {
            News::Joined { seat: k, again } => {
                let name = s.door.name(k).unwrap_or("Player").to_string();
                if !again {
                    s.seats[k] = Seat { purse: vec![1.0; self.rules.messages.len()], ..Seat::default() };
                    self.players[k] = Some(Player { here: false, ..Player::new(&name) });
                    self.greet(k);
                }
                let Some(s) = self.role.serve() else { return };
                let seat = &mut s.seats[k];
                // Hat er sein Programm neu gestartet, zählt er seine Eingaben wieder von vorn
                seat.queue.restart();
                seat.ready = false;
                self.begin(k);
            }
            News::Lost { seat: k } => {
                s.seats[k].ready = false;
                if let Some(p) = &mut self.players[k] {
                    p.here = false;
                    // Losgelassen, sonst läuft er weiter
                    p.turn(Default::default());
                }
                self.deeds.extend(s.seats[k].met.then_some(Deed::Lost(k)));
                s.changed = true;
            }
            News::Left { seat: k, why } => {
                // Wer neben ihm saß, geht mit
                let now = self.now;
                for j in 0..s.seats.len() {
                    if s.seats[j].with.take_if(|m| *m == k).is_some() {
                        s.door.kick(j, &why, &mut *s.line, now);
                    }
                }
                // Einer von hier, den das Spiel hinauswarf
                self.mates.list.retain(|_, m| m.seat != Some(k));
                let met = std::mem::take(&mut s.seats[k]).met;
                s.changed = true;
                if let Some(p) = self.players[k].take() {
                    self.deeds.extend((met || local || p.bot).then_some(Deed::Leave(k, why, p.serial)));
                    self.parted.push((k, p));
                }
            }
            News::Letter { seat: k, stream: TALK, data } => match Letter::read(&data, &self.rules) {
                Ok(Letter::Ready { epoch }) if epoch == s.epoch => {
                    // Auch wer seine Welt neu aufgebaut hat, fängt von vorn an
                    self.ready(k);
                    self.strike(k, 2.0);
                }
                // Für die vorige Szene. Das kommt vor, aber nicht oft
                Ok(Letter::Ready { .. }) => self.strike(k, 1.0),
                Ok(Letter::Say { message, at, args }) => self.said(k, message, at, args),
                Ok(Letter::Able(key)) if self.rules.desc.hand_over => {
                    s.seats[k].able = Some(key);
                    self.strike(k, 1.0);
                }
                Ok(Letter::Sim(b)) => {
                    let weight = self.wished(k, &b);
                    self.strike(k, weight);
                }
                Ok(Letter::With(secret)) => {
                    if !self.sit_beside(k, &secret) {
                        self.strike(k, 5.0);
                    }
                }
                Ok(Letter::Order(t)) => self.ordered(k, &t),
                _ => self.strike(k, 20.0),
            },
            News::Letter { seat: k, .. } => self.strike(k, 20.0),
            News::Card { seat: k, data } => {
                if self.card(k, &data).is_none() {
                    self.strike(k, 10.0);
                }
            }
        }
    }
    /// Er gehört zu dem mit diesem Geheimnis, und das kennt nur dessen Programm
    fn sit_beside(&mut self, k: usize, secret: &[u8; 16]) -> bool {
        let Some(s) = self.role.serve() else { return false };
        let Some(m) = s.door.holder(secret).filter(|m| *m != k && s.seats[*m].with.is_none()) else { return false };
        // Sitzt schon jemand neben ihm, ist er selbst ein Erster
        let count = s.seats.iter().enumerate().filter(|(j, s)| *j != k && s.with == Some(m)).count();
        if count >= MATES || s.seats.iter().any(|s| s.with == Some(k)) {
            return false;
        }
        s.seats[k].with = Some(m);
        true
    }
    pub(in crate::net) fn strike(&mut self, k: usize, weight: f32) {
        let now = self.now;
        if let Some(s) = self.role.serve()
            && s.door.strike(k, weight)
        {
            s.door.kick(k, "kicked: too much that makes no sense", &mut *s.line, now);
        }
    }
    fn ready(&mut self, k: usize) {
        let Some(s) = self.role.serve() else { return };
        let seat = &mut s.seats[k];
        let again = std::mem::replace(&mut seat.ready, true);
        (seat.kinds, seat.gone, seat.told, seat.heired) = (0, 0, false, false);
        // War seine Leitung weg, haben sich vielleicht auch die anderen bewegt
        s.will.take_if(|_| s.heir.is_some_and(|h| h.seat == k));
        seat.view.get_or_insert_with(|| View::new(k)).reset();
        let first = !std::mem::replace(&mut seat.met, true);
        if let Some(p) = &mut self.players[k] {
            p.here = true;
        }
        s.sim.anew(k);
        s.changed = true;
        if first || !again {
            self.deeds.push(if first { Deed::Join(k) } else { Deed::Back(k) });
        }
    }
    /// Nachricht eines Gastes: Sorte, Häufigkeit und Werte prüfen
    fn said(&mut self, k: usize, message: usize, at: u32, args: Vec<Value>) {
        let m = &self.rules.messages[message];
        let Some(s) = self.role.serve() else { return };
        let seat = &mut s.seats[k];
        if m.from == From::Server {
            return self.strike(k, 20.0);
        }
        if !seat.met || (k >= self.rules.desc.players && !m.watchers) {
            // Noch aus der vorigen Szene, hier kennt ihn niemand. Oder er soll nur zusehen
            return;
        }
        let Some(purse) = seat.purse.get_mut(message).filter(|p| **p >= 1.0) else {
            (s.refused, seat.refused) = (s.refused + 1, seat.refused + 1);
            return self.strike(k, 0.5);
        };
        *purse -= 1.0;
        seat.saw(at, self.stage.secs, 0.0);
        // Von etwas zu sprechen, das er nicht sehen darf, verriete dem Skript mehr, als er wissen kann
        let seen = |n: u16| self.stage.shelf.get(n).is_some_and(|t| (t.who & !t.veiled) >> k & 1 == 1);
        let fit = |v: Value| match v {
            Value::Thing(n) if !seen(n) => Value::None,
            Value::Text(t) => Value::Text(clean(t)),
            v => v,
        };
        let args = args.into_iter().map(fit).collect();
        self.deeds.push(Deed::Say { message, from: Some(k), to: None, args });
    }
    fn card(&mut self, k: usize, data: &[u8]) -> Option<()> {
        let (kind, data) = data.split_last()?;
        if kind & SORT == VOICE {
            // Reden hängt an keiner Szene
            return self.spoken(k, data);
        }
        let Some(s) = self.role.serve() else { return Some(()) };
        if kind & 63 != s.epoch & 63 {
            // Noch aus der vorigen Szene
            return Some(());
        }
        if kind & SORT == SAY {
            let Ok(Letter::Say { message, at, args }) = Letter::read(data, &self.rules) else { return None };
            self.said(k, message, at, args);
            return Some(());
        }
        if kind & SORT != STATE {
            return None;
        }
        let mut r = Reader::new(data);
        let mut eye = [0.0; 3];
        for v in &mut eye {
            *v = r.signed().ok()?.clamp(-FAR, FAR) as f32;
        }
        let all = read_presses(&mut r).ok()?;
        let seat = &mut s.seats[k];
        if seat.ready {
            seat.eye = eye.into();
            seat.queue.push(all);
        }
        Some(())
    }
}

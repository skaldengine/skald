//! Die Seite, die entscheidet, sobald sie jemanden hereinlässt: Eingaben annehmen, Stände verschicken.
mod around;
mod out;
mod tales;

use super::{
    Deed, Net, Player,
    letters::{Heir, Letter, Peer, SAY, SORT, STATE, VOICE, roster},
    moment::meant,
    past::Past,
    rules::From,
    stage::Name,
    voice::Phone,
};
use glam::Vec3;
use skald_net::{
    bits::Reader,
    conn::TALK,
    door::{Host as Door, News},
    line::{Line, SEC},
    secret::Key,
    share::{Queue, Value, View, read_presses},
};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Seat {
    pub queue: Queue,
    pub view: Option<View>,
    /// Kamera, solange er keine Figur hat
    eye: Vec3,
    /// Seine Szene steht
    pub ready: bool,
    /// Er war schon einmal da
    pub met: bool,
    kinds: usize,
    gone: usize,
    /// Er weiß, was zerbrochen und gefällt ist
    told: bool,
    /// Er könnte weitermachen, wenn dieser Server geht: sein Schlüssel dafür
    pub able: Option<Key>,
    /// Er weiß, wer es wird
    pub heired: bool,
    /// Noch erlaubte Nachrichten je Sorte
    purse: Vec<f32>,
    pub(super) phone: Phone,
    /// Augenblick der anderen, den er zuletzt sah
    pub seen: u32,
}
pub struct Serve {
    pub door: Door,
    pub line: Box<dyn Line>,
    pub seats: Vec<Seat>,
    pub session: u64,
    pub epoch: u8,
    /// Wann der nächste Stand fällig ist, Sekunden der Stage
    due: f64,
    pub past: Past,
    pinged: f64,
    /// Zerbrochenes, das erst im Spiel entstand
    wounds: BTreeMap<u32, Name>,
    /// Wer nach diesem Server weitermacht und was er schon über die anderen weiß
    pub heir: Option<Heir>,
    pub will: Option<Vec<Peer>>,
    /// Verworfene Nachrichten
    pub refused: u32,
}
impl Serve {
    pub fn new(door: Door, line: Box<dyn Line>) -> Self {
        let seats = (0..door.size()).map(|_| Seat::default()).collect();
        let session = u64::from_le_bytes(skald_net::secret::random());
        Self {
            door,
            line,
            seats,
            session,
            epoch: 0,
            due: 0.0,
            past: Past::default(),
            pinged: 0.0,
            wounds: BTreeMap::new(),
            heir: None,
            will: None,
            refused: 0,
        }
    }
    /// Andere Szene: Alle müssen sie erst laden
    pub fn fresh(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        (self.due, self.pinged) = (0.0, 0.0);
        self.past.clear();
        self.wounds.clear();
        for s in &mut self.seats {
            // Auch das Skript der neuen Szene hat noch niemanden begrüßt
            (s.ready, s.met) = (false, false);
        }
    }
    pub fn write(&mut self, k: usize, b: &[u8]) {
        if let Some(c) = self.door.conn(k)
            && !c.write(TALK, b)
        {
            c.close("the connection is too slow");
        }
    }
}
impl Net {
    fn begin(&mut self, k: usize) {
        let scene = self.scene.clone();
        let Some(s) = self.role.serve() else { return };
        let b = Letter::Begin { session: s.session, epoch: s.epoch, scene };
        let b = b.write(&self.rules);
        s.write(k, &b);
    }
    pub(super) fn begin_all(&mut self) {
        let taken: Vec<usize> = self.role.serve().map(|s| s.door.taken().collect()).unwrap_or_default();
        let me = self.me;
        taken.into_iter().filter(|k| Some(*k) != me).for_each(|k| self.begin(k));
    }
    pub(super) fn tell_roster(&mut self) {
        let b = roster(&self.players).write(&self.rules);
        let Some(s) = self.role.serve() else { return };
        for k in 0..s.seats.len() {
            if s.seats[k].ready {
                s.write(k, &b);
            }
        }
    }
    /// Post lesen
    pub(super) fn hear_guests(&mut self, dt: f32) {
        let now = self.now;
        let Some(s) = self.role.serve() else { return };
        s.door.pump(&mut *s.line, now);
        for (k, seat) in s.seats.iter_mut().enumerate() {
            if let (Some(c), Some(v)) = (s.door.conn(k), &mut seat.view) {
                c.fate.drain(..).for_each(|(tag, ok)| v.fate(tag, ok));
            }
            seat.queue.earn(dt);
            seat.purse.resize(self.rules.messages.len(), 1.0);
            for (p, m) in seat.purse.iter_mut().zip(&self.rules.messages) {
                *p = (*p + m.rate * dt).min(m.rate.max(1.0));
            }
        }
        for n in std::mem::take(&mut s.door.news) {
            self.news(n);
        }
    }
    fn news(&mut self, n: News) {
        let Some(s) = self.role.serve() else { return };
        match n {
            News::Joined { seat: k, again } => {
                let name = s.door.name(k).unwrap_or("Player").to_string();
                let seat = &mut s.seats[k];
                if !again {
                    *seat = Seat::default();
                    self.players[k] = Some(Player { here: false, ..Player::new(&name) });
                }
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
                self.tell_roster();
            }
            News::Left { seat: k, why } => {
                let met = std::mem::take(&mut s.seats[k]).met;
                if let Some(p) = self.players[k].take() {
                    self.deeds.extend((met || p.bot).then_some(Deed::Leave(k, why, p.serial)));
                    self.parted.push((k, p));
                }
                self.tell_roster();
            }
            News::Letter { seat: k, stream: TALK, data } => match Letter::read(&data, &self.rules) {
                Ok(Letter::Ready { epoch }) if epoch == s.epoch => {
                    // Auch wer seine Welt neu aufgebaut hat, fängt von vorn an
                    self.ready(k);
                    self.strike(k, 2.0);
                }
                Ok(Letter::Ready { .. }) => {}
                Ok(Letter::Say { message, at, args }) => self.said(k, message, at, args),
                Ok(Letter::Able(key)) if self.rules.desc.hand_over => s.seats[k].able = Some(key),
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
    fn strike(&mut self, k: usize, weight: f32) {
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
        self.tell_roster();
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
        if seat.purse[message] < 1.0 {
            s.refused += 1;
            return self.strike(k, 0.5);
        }
        seat.purse[message] -= 1.0;
        seat.seen = at;
        // Von etwas zu sprechen, das er nicht sehen darf, verriete dem Skript mehr, als er wissen kann
        let seen = |n: u16| self.stage.shelf.get(n).is_some_and(|t| t.who >> k & 1 == 1);
        let args = args.into_iter().map(|v| if matches!(v, Value::Thing(n) if !seen(n)) { Value::None } else { v });
        let args = args.collect();
        self.deeds.push(Deed::Say { message, from: Some(k), args });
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
            *v = r.signed().ok()? as f32;
        }
        let all = read_presses(&mut r).ok()?;
        let seat = &mut s.seats[k];
        if seat.ready {
            seat.eye = eye.into();
            seat.queue.push(all);
        }
        Some(())
    }
    /// Wie weit `k` hinter dem Server zurück sieht, Sekunden der Stage
    pub fn sees(&mut self, k: usize) -> Option<f64> {
        let secs = self.stage.secs;
        let most = self.rules.desc.rewind as f64 / 1000.0;
        let s = self.role.serve()?;
        let at = meant(s.seats.get(k)?.seen, secs * super::FINE)? / super::FINE;
        // Älter als erlaubt gilt nicht, und niemand sieht die Zukunft
        (Some(k) != self.me).then_some(at.clamp(secs - most, secs))
    }
}
/// Geduld, bis ein Platz verfällt
pub fn grace(secs: f32) -> u64 {
    (secs.max(0.0) as f64 * SEC as f64) as u64
}

//! Die Seite, die entscheidet, sobald sie jemanden hereinlässt: Eingaben annehmen, Stände verschicken.
mod around;
mod out;
mod post;
mod sim;
mod tales;
mod veil;

use super::{
    Net,
    letters::{Heir, Letter, Peer, roster},
    moment::meant,
    past::Past,
    stage::Name,
    voice::Phone,
};
use glam::Vec3;
use skald_net::{
    conn::TALK,
    door::Host as Door,
    line::{Line, SEC},
    secret::Key,
    share::{Queue, View},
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
    /// Er sitzt neben dem auf diesem Platz und sieht die Welt durch dessen Leitung
    pub with: Option<usize>,
    /// Er weiß, was zerbrochen und gefällt ist
    told: bool,
    /// Er könnte weitermachen, wenn dieser Server geht: sein Schlüssel dafür
    pub able: Option<Key>,
    /// Er weiß, wer es wird
    pub heired: bool,
    /// Noch erlaubte Nachrichten je Sorte
    purse: Vec<f32>,
    /// Nachrichten, für die nichts mehr darin war
    pub(super) refused: u32,
    pub(super) phone: Phone,
    /// Augenblick der anderen, den er zuletzt sah
    pub seen: u32,
    /// Wie weit er gewöhnlich zurück ist, Sekunden
    pub(super) lag: Option<f64>,
}
impl Seat {
    /// Bei dieser Eingabe, `dt` Sekunden lang, sah er diesen Augenblick. `now`: Sekunden der Stage
    pub fn saw(&mut self, at: u32, now: f64, dt: f32) {
        self.seen = at;
        let Some(t) = meant(at, now * super::FINE) else { return };
        let ago = (now - t / super::FINE).clamp(0.0, 2.0);
        let lag = self.lag.get_or_insert(ago);
        *lag += (ago - *lag) * (dt as f64 / 1.5).min(1.0);
    }
}
impl Seat {
    /// Bekommt er über seine Leitung, was in der Welt geschieht?
    pub fn reads(&self) -> bool {
        self.ready && self.with.is_none()
    }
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
    pub veil: veil::Veil,
    pinged: f64,
    /// Zerbrochenes, das erst im Spiel entstand
    wounds: BTreeMap<u32, Name>,
    /// Wer nach diesem Server weitermacht und was er schon über die anderen weiß
    pub heir: Option<Heir>,
    pub will: Option<Vec<Peer>>,
    /// Verworfene Nachrichten
    pub refused: u32,
    /// Die Liste der Mitspieler ist neu. Kommen viele zugleich, geht sie trotzdem nur einmal hinaus
    changed: bool,
    sim: sim::Asked,
    pub(super) cost: Cost,
}
/// Was der Server in dieser Szene für die anderen tat, Sekunden für alle zusammen
#[derive(Default)]
pub(super) struct Cost {
    pub steps: u32,
    /// Nachsehen, wer wen sieht
    pub sight: f64,
    /// Stände packen und verschicken
    pub send: f64,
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
            veil: Default::default(),
            pinged: 0.0,
            wounds: BTreeMap::new(),
            heir: None,
            will: None,
            refused: 0,
            changed: false,
            sim: sim::Asked::default(),
            cost: Cost::default(),
        }
    }
    /// Andere Szene: Alle müssen sie erst laden
    pub fn fresh(&mut self) {
        self.epoch = self.epoch.wrapping_add(1);
        (self.due, self.pinged) = (0.0, 0.0);
        self.past.clear();
        self.veil = Default::default();
        self.wounds.clear();
        self.sim = sim::Asked::default();
        self.cost = Cost::default();
        for s in &mut self.seats {
            // Auch das Skript der neuen Szene hat noch niemanden begrüßt
            (s.ready, s.met, s.lag) = (false, false, None);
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
        let here = self.locals();
        taken.into_iter().filter(|k| here.iter().all(|l| l.0 != *k)).for_each(|k| self.begin(k));
    }
    pub(super) fn tell_roster(&mut self) {
        let b = roster(&self.players).write(&self.rules);
        let Some(s) = self.role.serve() else { return };
        s.changed = false;
        for k in 0..s.seats.len() {
            if s.seats[k].reads() {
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
        // Noch bevor ein Skript jemandem von den Neuen erzählt
        if self.role.serve().is_some_and(|s| s.changed) {
            self.tell_roster();
        }
    }
    /// Wie weit `k` hinter dem Server zurück sieht, Sekunden der Stage
    pub fn sees(&mut self, k: usize) -> Option<f64> {
        let (secs, here) = (self.stage.secs, self.is_local(k));
        let most = self.rules.desc.rewind as f64 / 1000.0;
        let s = self.role.serve()?;
        let seat = s.seats.get(k)?;
        let at = meant(seat.seen, secs * super::FINE)? / super::FINE;
        // Eine Leitung schwankt etwas. Wer sich für jeden Schuss einen Augenblick aussucht, trifft daneben
        let at = seat.lag.map_or(at, |l| at.clamp(secs - l - SWAY, secs - l + SWAY));
        // Älter als erlaubt gilt nicht, und niemand sieht die Zukunft
        (!here).then_some(at.clamp(secs - most, secs))
    }
}
/// So weit darf der Augenblick, den jemand gesehen haben will, vom gewohnten abweichen, Sekunden
const SWAY: f64 = 0.1;
/// Geduld, bis ein Platz verfällt
pub fn grace(secs: f32) -> u64 {
    (secs.max(0.0) as f64 * SEC as f64) as u64
}

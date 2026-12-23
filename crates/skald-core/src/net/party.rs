//! Ein Server und seine Mitspieler in einem Programm, verbunden über eine gerechnete schlechte Leitung. Läuft schneller
//! als die Uhr und jedes Mal gleich: für `skald net sim`, für Testspieler und für Prüfungen.
use super::{HostOpts, JoinOpts, Net, Role};
use crate::{assets::Assets, input::Input, script::Game};
use anyhow::{Context, Result, bail};
use glam::Vec3;
use serde_json::{Value, json};
use skald_net::{
    door::Phase,
    line::{Air, Quality, SEC, Time},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    net::SocketAddr,
    time::Instant,
};

#[derive(Clone)]
pub struct PartyOpts {
    pub scene: String,
    pub players: usize,
    pub quality: Quality,
    pub seed: u64,
    /// Testspieler, der bei jedem Mitspieler die Eingaben macht
    pub bot: Option<String>,
}
pub struct Member {
    pub game: Game,
    pub at: SocketAddr,
    /// Mikrosekunden je Bild. Nicht jeder hat denselben Bildschirm
    frame: Time,
    next: Time,
    /// Abstand anderer Figuren und Dinge von dort, wo sie im gezeigten Augenblick wirklich waren
    off: (f64, u32, f32),
    /// Erstes Urteil des Testspielers: `ok` und `text`. Was er danach noch sagt, zählt nicht mehr
    pub word: Option<Value>,
}
pub struct Party {
    pub air: Air,
    pub host: Member,
    pub guests: Vec<Member>,
    pub now: Time,
    /// Wo beim Server alles war
    trace: VecDeque<(f64, BTreeMap<u16, Vec3>)>,
    /// Längster und gesamter Schritt des Servers, Sekunden, und ihre Zahl
    pub work: (f64, f64, u32),
}
/// Bilder je Sekunde der Mitspieler, reihum
const RATES: [u64; 4] = [60, 75, 144, 40];
const SERVER: &str = "10.0.0.1:7461";

fn quiet(dt: f32) -> Input {
    Input { dt, ..Default::default() }
}
/// Verbindung eines Spiels
fn net(g: &Game) -> Result<&RefCell<Net>> {
    g.net.as_deref().context("this game has no net.toml, there is nothing to play together")
}
impl Party {
    pub fn new(a: &Assets, o: &PartyOpts) -> Result<Self> {
        let air = Air::new(o.seed, o.quality);
        let host = Game::new(a, &o.scene, Default::default())?;
        let at: SocketAddr = SERVER.parse()?;
        {
            let mut n = net(&host)?.borrow_mut();
            n.set_time(SEC);
            n.host(HostOpts { player: None, line: Some(Box::new(air.wire(at))), ..Default::default() })?;
        }
        let most = net(&host)?.borrow().rules.desc.players;
        if o.players > most {
            bail!("{} players: net.toml allows {most}", o.players);
        }
        let member =
            |game, at, rate: u64| Member { game, at, frame: SEC / rate, next: SEC, off: (0.0, 0, 0.0), word: None };
        let mut p = Self {
            air,
            host: member(host, at, 60),
            guests: vec![],
            now: SEC,
            trace: VecDeque::new(),
            work: (0.0, 0.0, 0),
        };
        for k in 0..o.players {
            p.enter(a, o, k)?;
        }
        Ok(p)
    }
    /// Ein Mitspieler mehr, auch mitten im Spiel. Einer nach dem anderen, damit jeder den Platz `k` bekommt
    pub fn enter(&mut self, a: &Assets, o: &PartyOpts, k: usize) -> Result<()> {
        let mut game = Game::new(a, &o.scene, Default::default())?;
        let at = SocketAddr::from(([10, 0, 1, k as u8 + 1], 5000));
        {
            let mut n = net(&game)?.borrow_mut();
            n.set_time(self.now);
            let line = Some(Box::new(self.air.wire(at)) as _);
            n.join(SERVER, JoinOpts { name: format!("Player {}", k + 1), line, ..Default::default() })?;
        }
        game.set_bot(a, o.bot.as_deref())?;
        let (frame, next) = (SEC / RATES[k % RATES.len()], self.now + k as Time * 3000);
        self.guests.push(Member { game, at, frame, next, off: (0.0, 0, 0.0), word: None });
        while !self.sits(k)? {
            self.step(a)?;
        }
        Ok(())
    }
    /// Hat er einen Platz? Ein Fehler sagt, warum er keinen bekommt
    fn sits(&self, k: usize) -> Result<bool> {
        let n = net(&self.guests[k].game)?.borrow();
        let phase = match &n.role {
            Role::Follow(f) => Some(&f.door.phase),
            Role::Roll(r) => r.guest().map(|g| &g.phase),
            _ => None,
        };
        match phase {
            Some(Phase::Over(why)) => bail!("player {}: {why}", k + 1),
            None => bail!("player {} was not let in", k + 1),
            Some(p) => Ok(matches!(p, Phase::In(_))),
        }
    }
    /// Sechzigstel Sekunde weiter. Ein Fehler nennt, bei wem er auftrat
    pub fn step(&mut self, a: &Assets) -> Result<()> {
        let end = self.now + SEC / 60;
        loop {
            let first = self.guests.iter().map(|g| g.next).chain([self.host.next]).min().unwrap_or(end);
            if first >= end {
                self.now = end;
                return Ok(());
            }
            self.now = first;
            self.air.advance(first);
            if self.host.next == first {
                let t = Instant::now();
                self.host.tick(a, first).context("server")?;
                let s = t.elapsed().as_secs_f64();
                self.work = (self.work.0.max(s), self.work.1 + s, self.work.2 + 1);
                self.remember()?;
            }
            for (k, g) in self.guests.iter_mut().enumerate().filter(|g| g.1.next == first) {
                g.tick(a, first).with_context(|| format!("player {}", k + 1))?;
                g.compare(&self.trace)?;
            }
        }
    }
    fn remember(&mut self) -> Result<()> {
        let n = net(&self.host.game)?.borrow();
        let w = self.host.game.world.borrow();
        let all = n.stage.live.iter().filter_map(|(id, l)| Some((l.net, w.get(*id)?.pos))).collect();
        self.trace.push_back((n.stage.secs, all));
        while self.trace.len() > 90 {
            self.trace.pop_front();
        }
        Ok(())
    }
    /// Gespielte Zeit
    pub fn seconds(&self) -> f32 {
        (self.now - SEC) as f32 / SEC as f32
    }
    /// Sind alle drin?
    pub fn ready(&self) -> bool {
        self.guests.iter().all(|g| g.game.net.as_ref().is_some_and(|n| n.borrow().online()))
    }
    /// Ist jemand hinausgefallen? Sein Grund
    pub fn lost(&self) -> Option<String> {
        self.guests.iter().enumerate().find_map(|(k, g)| match &g.game.net.as_ref()?.borrow().role {
            Role::Follow(f) => match &f.door.phase {
                Phase::Over(why) => Some(format!("player {}: {why}", k + 1)),
                _ => None,
            },
            Role::Roll(r) => match r.guest().map(|g| &g.phase) {
                Some(Phase::Over(why)) => Some(format!("player {}: {why}", k + 1)),
                Some(_) => None,
                None => Some(format!("player {} is no longer connected", k + 1)),
            },
            _ => Some(format!("player {} is no longer connected", k + 1)),
        })
    }
    /// Zahlen für Menschen und Agenten
    pub fn report(&mut self) -> Value {
        let secs = (self.now - SEC) as f64 / SEC as f64;
        let round = |v: f64| (v * 1000.0).round() / 1000.0;
        let mut players = vec![];
        for (k, g) in self.guests.iter().enumerate() {
            let Some(n) = &g.game.net else { continue };
            let s: BTreeMap<_, _> = n.borrow_mut().stats().into_iter().collect();
            let get = |k: &str| s.get(k).copied().unwrap_or(0.0);
            if let Role::Roll(r) = &n.borrow().role {
                players.push(json!({
                    "player": k + 1,
                    "frames_per_second": SEC / g.frame,
                    "ping_ms": get("ping").round(),
                    "received_kb_per_s": round(get("got_kb") / secs),
                    "sent_kb_per_s": round(get("sent_kb") / secs),
                    "steps": get("steps"),
                    "steps_computed_again": get("computed_again"),
                    "desyncs": get("desyncs"),
                    "last_desync": r.fault,
                    "bot": g.word,
                }));
                continue;
            }
            players.push(json!({
                "player": k + 1,
                "frames_per_second": SEC / g.frame,
                "ping_ms": get("ping").round(),
                "shown_delay_ms": get("delay").round(),
                "received_kb_per_s": round(get("got_kb") / secs),
                "sent_kb_per_s": round(get("sent_kb") / secs),
                "corrections": get("corrections"),
                "corrected_m": round(get("corrected_m")),
                "bot": g.word,
                "others_off_m": { "mean": round(g.off.0 / g.off.1.max(1) as f64), "worst": round(g.off.2 as f64) },
            }));
        }
        let mut kinds: BTreeMap<String, [u64; 2]> = BTreeMap::new();
        if let Some(n) = &self.host.game.net {
            let mut n = n.borrow_mut();
            let mut names: Vec<_> = n.rules.plans.iter().map(|p| p.name.clone()).collect();
            names.push("overhead".into());
            for v in n.role.serve().iter().flat_map(|s| &s.seats).filter_map(|s| s.view.as_ref()) {
                for (t, name) in v.tally.iter().zip(&names) {
                    let k = kinds.entry(name.clone()).or_default();
                    (k[0], k[1]) = (k[0] + t.bits, k[1] + t.updates);
                }
            }
        }
        let per = 1.0 / secs / self.guests.len().max(1) as f64;
        let kinds: BTreeMap<_, _> = kinds
            .into_iter()
            .filter(|k| k.1[0] > 0)
            .map(|(n, [bits, updates])| {
                let each = json!({
                    "bytes_per_s": (bits as f64 / 8.0 * per).round(),
                    "updates_per_s": (updates as f64 * per).round(),
                });
                (n, each)
            })
            .collect();
        let (sent, lost) = self.air.count();
        json!({
            "seconds": round(secs),
            "players": players,
            "state_per_player": kinds,
            "packets": { "sent": sent, "lost": lost },
            "server_step_ms": {
                "mean": round(self.work.1 / self.work.2.max(1) as f64 * 1000.0),
                "slowest": round(self.work.0 * 1000.0),
            },
        })
    }
}
impl Member {
    fn tick(&mut self, a: &Assets, now: Time) -> Result<()> {
        net(&self.game)?.borrow_mut().set_time(now);
        self.next = now + self.frame;
        self.game.tick(a, quiet(self.frame as f32 / SEC as f32), [1920, 1080])?;
        let mut w = self.game.world.borrow_mut();
        w.audio.clear();
        if self.word.is_none() {
            self.word = w.store.get("_test").cloned();
        }
        drop(w);
        // Nachspielen lässt sich hier nichts, und bei langen Läufen würde es viel
        self.game.replay.frames.clear();
        Ok(())
    }
    fn compare(&mut self, trace: &VecDeque<(f64, BTreeMap<u16, Vec3>)>) -> Result<()> {
        let n = net(&self.game)?.borrow();
        let Role::Follow(f) = &n.role else { return Ok(()) };
        if f.here.is_none() {
            return Ok(());
        }
        let t = f.shown / super::FINE - 2.0 / super::FINE;
        let k = trace.partition_point(|s| s.0 <= t);
        let (Some(a), Some(b)) = (trace.get(k.wrapping_sub(1)), trace.get(k)) else { return Ok(()) };
        let u = ((t - a.0) / (b.0 - a.0).max(1e-6)) as f32;
        let w = self.game.world.borrow();
        for (id, l) in n.stage.live.iter().filter(|l| Some(*l.0) != f.own.ent) {
            let (Some(p), Some(q), Some(e)) = (a.1.get(&l.net), b.1.get(&l.net), w.get(*id)) else { continue };
            // Hängt es an etwas, folgt es dem, und ein Sprung hat kein Dazwischen
            if !e.visible || e.attach.is_some() || p.distance(*q) > 1.0 {
                continue;
            }
            let d = p.lerp(*q, u).distance(e.pos);
            self.off = (self.off.0 + d as f64, self.off.1 + 1, self.off.2.max(d));
        }
        Ok(())
    }
}

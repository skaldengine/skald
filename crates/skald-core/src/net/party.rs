//! Ein Server und seine Mitspieler in einem Programm, verbunden über eine gerechnete schlechte Leitung. Läuft schneller
//! als die Uhr und jedes Mal gleich: für `skald net sim`, für Testspieler und für Prüfungen.
mod report;
mod server;
mod table;

pub use table::Turn;

use super::{JoinOpts, Net, Role};
use crate::{assets::Assets, input::Input, script::Game};
use anyhow::{Context, Result, bail};
use glam::Vec3;
use serde_json::Value;
use skald_net::{
    door::Phase,
    line::{Air, Line, Quality, SEC, Time, Wire},
    relay::{Limits, Relay},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    net::SocketAddr,
    path::PathBuf,
    time::Instant,
};

#[derive(Clone)]
pub struct PartyOpts {
    pub scene: String,
    pub players: usize,
    /// Dazu so viele, die nur zusehen
    pub watchers: usize,
    pub quality: Quality,
    pub seed: u64,
    /// Testspieler, der bei jedem Mitspieler die Eingaben macht
    pub bot: Option<String>,
    /// Alles geht über einen Vermittler, als ließe kein Router jemanden herein
    pub relay: bool,
    /// Die Welt bleibt und liegt in diesem Ordner
    pub world: Option<PathBuf>,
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
    desk: Option<(Relay, Wire)>,
    /// Womit andere hierher finden: Adresse oder Code
    to: String,
    /// Wo beim Server alles war
    trace: VecDeque<(f64, BTreeMap<u16, Vec3>)>,
    /// Längster und gesamter Schritt des Servers, Sekunden, und ihre Zahl
    pub work: (f64, f64, u32),
}
/// Bilder je Sekunde der Mitspieler, reihum
const RATES: [u64; 4] = [60, 75, 144, 40];
const HD: [u32; 2] = [1920, 1080];
const SERVER: &str = "10.0.0.1:7461";
const RELAY: &str = "10.0.0.2:7459";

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
        let (at, middle): (SocketAddr, SocketAddr) = (SERVER.parse()?, RELAY.parse()?);
        let desk = o.relay.then(|| (Relay::new(Limits::default()), air.wire(middle)));
        let host = server::open(a, o, &air, SEC)?;
        let (most, seats) = net(&host).map(|n| (n.borrow().rules.desc.players, n.borrow().rules.desc.watchers))?;
        if o.players > most || o.watchers > seats {
            bail!("{} players and {} watchers: net.toml allows {most} and {seats}", o.players, o.watchers);
        }
        let member =
            |game, at, rate: u64| Member { game, at, frame: SEC / rate, next: SEC, off: (0.0, 0, 0.0), word: None };
        let mut p = Self {
            air,
            host: member(host, at, 60),
            guests: vec![],
            now: SEC,
            desk,
            to: SERVER.into(),
            trace: VecDeque::new(),
            work: (0.0, 0.0, 0),
        };
        while o.relay && p.to == SERVER {
            p.step(a)?;
            let code = net(&p.host.game)?.borrow_mut().room_code();
            code.into_iter().for_each(|c| p.to = c);
            if p.seconds() > 10.0 {
                bail!("the relay did not open a room within 10 s");
            }
        }
        for k in 0..o.players + o.watchers {
            p.enter(a, o, k)?;
        }
        Ok(p)
    }
    /// Ein Mitspieler mehr, auch mitten im Spiel. Einer nach dem anderen, damit jeder den Platz `k` bekommt.
    /// Ab `o.players` sieht er nur zu
    pub fn enter(&mut self, a: &Assets, o: &PartyOpts, k: usize) -> Result<()> {
        let mut game = Game::new(a, &o.scene, Default::default())?;
        let at = SocketAddr::from(([10, 0, 1, k as u8 + 1], 5000));
        {
            let mut n = net(&game)?.borrow_mut();
            n.set_time(self.now);
            let line = Some(Box::new(self.air.wire(at)) as _);
            // Setzt sich hier noch jemand dazu, hat auch er seine Leitung
            let air = self.air.clone();
            n.mates.lines = Some(Box::new(move |i| -> Box<dyn Line> {
                Box::new(air.wire(SocketAddr::new(at.ip(), at.port() + i as u16)))
            }));
            let (name, watch) = (format!("Player {}", k + 1), k >= o.players);
            n.join(&self.to, JoinOpts { name, line, watch, direct: Some(false), ..Default::default() })?;
        }
        game.set_bot(a, o.bot.as_deref())?;
        let (frame, next) = (SEC / RATES[k % RATES.len()], self.now + k as Time * 3000);
        self.guests.push(Member { game, at, frame, next, off: (0.0, 0, 0.0), word: None });
        let most = self.now + 20 * SEC;
        while !self.sits(k)? {
            self.step(a)?;
            if self.now > most {
                bail!("player {} was not let in within 20 s. Does the script of the scene use skald/net?", k + 1);
            }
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
            None => match &n.ended {
                Some(why) => bail!("player {}: {why}", k + 1),
                None => bail!("player {} was not let in", k + 1),
            },
            Some(p) => Ok(matches!(p, Phase::In(_))),
        }
    }
    /// Sechzigstel Sekunde weiter. Ein Fehler nennt, bei wem er auftrat
    pub fn step(&mut self, a: &Assets) -> Result<()> {
        self.until(a, self.now + SEC / 60)
    }
    fn until(&mut self, a: &Assets, end: Time) -> Result<()> {
        loop {
            let first = self.guests.iter().map(|g| g.next).chain([self.host.next]).min().unwrap_or(end);
            if first >= end {
                self.now = end;
                return Ok(());
            }
            self.now = first;
            self.air.advance(first);
            self.desk.iter_mut().for_each(|(r, w)| r.pump(w, first));
            if self.host.next == first {
                let t = Instant::now();
                self.host.tick(a, first, quiet(self.host.frame as f32 / SEC as f32), HD, false).context("server")?;
                let s = t.elapsed().as_secs_f64();
                self.work = (self.work.0.max(s), self.work.1 + s, self.work.2 + 1);
                self.remember()?;
            }
            for (k, g) in self.guests.iter_mut().enumerate().filter(|g| g.1.next == first) {
                let i = quiet(g.frame as f32 / SEC as f32);
                g.tick(a, first, i, HD, false).with_context(|| format!("player {}", k + 1))?;
                g.compare(&self.trace)?;
            }
        }
    }
    fn remember(&mut self) -> Result<()> {
        let n = net(&self.host.game)?.borrow();
        if !n.online() {
            // Er ging, und was jetzt gilt, weiß ein anderer
            self.trace.clear();
            return Ok(());
        }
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
        let gone = |k: usize, why: Option<&String>| match why {
            Some(why) => format!("player {}: {why}", k + 1),
            None => format!("player {} is no longer connected", k + 1),
        };
        let nets = self.guests.iter().enumerate().filter_map(|(k, g)| Some((k, g.game.net.as_ref()?.borrow())));
        nets.into_iter().find_map(|(k, n)| match &n.role {
            Role::Follow(f) => match &f.door.phase {
                Phase::Over(why) => Some(gone(k, Some(why))),
                _ => None,
            },
            Role::Roll(r) => match r.guest().map(|g| &g.phase) {
                Some(Phase::Over(why)) => Some(gone(k, Some(why))),
                Some(_) => None,
                None => Some(gone(k, None)),
            },
            // Er macht für den Server weiter
            Role::Serve(_) => None,
            Role::Alone => Some(gone(k, n.ended.as_ref())),
        })
    }
}
impl Member {
    /// `heard`: Seine Klänge holt jemand ab
    fn tick(&mut self, a: &Assets, now: Time, keys: Input, out: [u32; 2], heard: bool) -> Result<()> {
        net(&self.game)?.borrow_mut().set_time(now);
        self.next = now + self.frame;
        self.game.tick(a, keys, out)?;
        let mut w = self.game.world.borrow_mut();
        if !heard {
            w.audio.clear();
        }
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
        let (w, own) = (self.game.world.borrow(), n.own_things());
        for (id, l) in n.stage.live.iter().filter(|l| !own.contains(l.0)) {
            let (Some(p), Some(q), Some(e)) = (a.1.get(&l.net), b.1.get(&l.net), w.get(*id)) else { continue };
            // Hängt es an etwas oder reitet es, folgt es dem, und ein Sprung hat kein Dazwischen
            let rides = e.char.as_ref().is_some_and(|c| c.mount.is_some());
            let along = w.is_carried(*id) || w.tree.above(*id).any(|up| own.contains(&up));
            if !e.visible || along || rides || p.distance(*q) > 1.0 {
                continue;
            }
            let d = p.lerp(*q, u).distance(e.pos);
            self.off = (self.off.0 + d as f64, self.off.1 + 1, self.off.2.max(d));
        }
        Ok(())
    }
}

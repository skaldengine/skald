//! `net.toml`: was geteilt wird. Hier wird daraus, welche Felder welche Sorte Ding auf der Leitung hat.
mod things;

use super::{lasting::WorldDesc, voice::VoiceDesc};
use crate::{assets::Assets, files, world::Entity};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Deserialize;
use skald_net::share::{Kind, Plan};
use std::collections::BTreeMap;
use things::{Fit, Sort, ThingDesc};

pub use things::{Make, Whom};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Model {
    Server,
    Rollback,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NetDesc {
    pub model: Model,
    pub players: usize,
    /// Plätze zum Zusehen, dazu
    pub watchers: usize,
    /// Plätze für eine Adresse, 0 = beliebig viele
    pub per_address: usize,
    /// Schritte je Sekunde
    pub tick: u32,
    /// Stände je Sekunde und Mitspieler
    pub send: u32,
    /// kB/s und Mitspieler
    pub budget: f32,
    /// ms, 0 = selbst wählen
    pub buffer: f32,
    pub rewind: f32,
    pub delay: u32,
    pub window: u32,
    /// Sekunden
    pub grace: f32,
    /// Geht der Server, macht ein Mitspieler weiter
    pub hand_over: bool,
    pub version: String,
    pub port: u16,
    pub directory: String,
    /// Vermittler für Räume. Angesprochen wird er erst, wenn jemand einen öffnet oder betritt
    pub relay: String,
    /// Dürfen dort zwei die Adresse des anderen erfahren, um es ohne ihn zu versuchen?
    pub direct: bool,
    /// Miteinander reden
    pub voice: Option<VoiceDesc>,
    /// Wie eine Welt, die bleibt, gesichert wird
    pub world: WorldDesc,
    /// Fertige Teile, die ein Baustein der Engine braucht
    with: Vec<String>,
    thing: BTreeMap<String, ThingDesc>,
    state: BTreeMap<String, String>,
    message: BTreeMap<String, MessageDesc>,
}
impl Default for NetDesc {
    fn default() -> Self {
        Self {
            model: Model::Server,
            players: 8,
            watchers: 0,
            per_address: 8,
            tick: 60,
            send: 30,
            budget: 64.0,
            buffer: 0.0,
            rewind: 250.0,
            delay: 1,
            window: 10,
            grace: 60.0,
            hand_over: false,
            version: String::new(),
            port: PORT,
            directory: String::new(),
            relay: String::new(),
            direct: true,
            voice: None,
            world: WorldDesc::default(),
            with: vec![],
            thing: BTreeMap::new(),
            state: BTreeMap::new(),
            message: BTreeMap::new(),
        }
    }
}
pub const PORT: u16 = 7461;
const PARTS_OF_ENGINE: [(&str, &str); 2] =
    [("match", include_str!("parts/match.toml")), ("goods", include_str!("parts/goods.toml"))];

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum From {
    #[default]
    Server,
    Client,
    Both,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct MessageDesc {
    from: From,
    args: Vec<String>,
    rate: f32,
    reliable: bool,
    /// Auch von denen, die nur zusehen
    watchers: bool,
}
impl Default for MessageDesc {
    fn default() -> Self {
        Self { from: From::Server, args: vec![], rate: 10.0, reliable: true, watchers: false }
    }
}
#[derive(Clone, Debug)]
pub struct Message {
    pub name: String,
    pub from: From,
    pub args: Vec<Kind>,
    pub rate: f32,
    pub reliable: bool,
    pub watchers: bool,
}
pub struct Rules {
    pub desc: NetDesc,
    /// Je Regel einer für jede Art von Ding, siehe [`Make`]. Am Ende die gemeinsamen Werte
    pub plans: Vec<Plan>,
    pub sorts: Vec<Sort>,
    pub messages: Vec<Message>,
}
fn kind(t: &str, at: &str) -> Result<Kind> {
    Kind::parse(t).map_err(|e| anyhow!("{at}: {e}"))
}
impl Rules {
    /// `None`: Das Spiel ist für einen allein
    pub fn load(a: &Assets) -> Result<Option<Self>> {
        let p = a.game.join("net.toml");
        if !files::exists(&p) {
            return Ok(None);
        }
        Self::parse(&files::read_to_string(&p)?).map(Some).context("net.toml")
    }
    pub fn parse(t: &str) -> Result<Self> {
        let mut desc: NetDesc = toml::from_str(t)?;
        for name in std::mem::take(&mut desc.with) {
            let Some((_, t)) = PARTS_OF_ENGINE.iter().find(|p| p.0 == name) else {
                let all: Vec<_> = PARTS_OF_ENGINE.iter().map(|p| p.0).collect();
                bail!("with: there is no part '{name}'. Possible: {}", all.join(", "));
            };
            let part: NetDesc = toml::from_str(t)?;
            // Was das Spiel selbst schreibt, gilt
            part.thing.into_iter().for_each(|(k, v)| {
                desc.thing.entry(k).or_insert(v);
            });
            part.state.into_iter().for_each(|(k, v)| {
                desc.state.entry(k).or_insert(v);
            });
            part.message.into_iter().for_each(|(k, v)| {
                desc.message.entry(k).or_insert(v);
            });
        }
        let most = if desc.model == Model::Rollback { 8 } else { 64 };
        ensure!((1..=most).contains(&desc.players), "players = {}: possible are 1 to {most}", desc.players);
        let seats = desc.players.saturating_add(desc.watchers);
        ensure!(seats <= 64, "players and watchers = {seats}: possible are 64 together");
        ensure!((10..=240).contains(&desc.tick), "tick = {}: possible are 10 to 240", desc.tick);
        ensure!((5..=120).contains(&desc.send), "send = {}: possible are 5 to 120", desc.send);
        ensure!(desc.budget >= 4.0, "budget = {}: at least 4 kB per second are needed", desc.budget);
        ensure!((2..=30).contains(&desc.window), "window = {}: possible are 2 to 30", desc.window);
        ensure!(desc.delay <= 10, "delay = {}: possible are 0 to 10", desc.delay);
        ensure!(desc.thing.len() <= 100, "more than 100 [thing.…] entries");
        ensure!((0.0..=1000.0).contains(&desc.rewind), "rewind = {}: possible are 0 to 1000 ms", desc.rewind);
        let every = desc.world.every;
        ensure!((1.0..=3600.0).contains(&every), "[world] every = {every}: possible are 1 to 3600 seconds");
        if let Some(v) = &desc.voice {
            ensure!((1.0..=1000.0).contains(&v.range), "[voice] range = {}: possible are 1 to 1000 m", v.range);
            ensure!((8.0..=64.0).contains(&v.rate), "[voice] rate = {}: possible are 8 to 64 kbit/s", v.rate);
        }
        if desc.model == Model::Rollback {
            ensure!(desc.voice.is_none(), "[voice] does not exist with model = \"rollback\"");
            ensure!(!desc.hand_over, "hand_over does not exist with model = \"rollback\"");
            if let Some((n, _)) = desc.thing.iter().find(|t| t.1.sight.on()) {
                bail!(
                    "[thing.{n}] sight does not exist with model = \"rollback\": there everybody computes everything"
                );
            }
            ensure!(desc.watchers == 0, "watchers do not exist with model = \"rollback\"");
            ensure!(desc.tick >= 20, "tick = {}: model = \"rollback\" needs at least 20", desc.tick);
            if let Some((n, _)) = desc.message.iter().find(|m| m.1.from == From::Both) {
                bail!("[message.{n}] from = \"both\" does not exist with model = \"rollback\"");
            }
        }
        let (mut plans, mut sorts) = (vec![], vec![]);
        for (name, d) in &desc.thing {
            let fit = Fit::parse(&d.fit).with_context(|| format!("[thing.{name}]"))?;
            for make in Make::ALL {
                let (p, s) = d.layout(name, fit.clone(), make)?;
                plans.push(p);
                sorts.push(s);
            }
        }
        let mut p = Plan { range: 0.0, ..Plan::new("state") };
        for (n, t) in &desc.state {
            p.add(n, kind(t, &format!("[state] {n}"))?);
        }
        plans.push(p);
        let message = |(name, m): (&String, &MessageDesc)| {
            let at = format!("[message.{name}] args");
            let args = m.args.iter().map(|t| kind(t, &at)).collect::<Result<_>>()?;
            ensure!(m.rate > 0.0, "[message.{name}] rate = {}: has to be more than 0", m.rate);
            let (from, rate, reliable, watchers) = (m.from, m.rate, m.reliable, m.watchers);
            Ok(Message { name: name.clone(), from, args, rate, reliable, watchers })
        };
        let messages: Vec<_> = desc.message.iter().map(message).collect::<Result<_>>()?;
        ensure!(messages.len() < 1 << 10, "more than 1023 [message.…] entries");
        const TAKEN: [&str; 14] = [
            "answer", "takeover", "join", "leave", "watch", "unwatch", "lost", "back", "player", "state", "field",
            "closed", "games", "room",
        ];
        if let Some(m) = messages.iter().find(|m| TAKEN.contains(&&m.name[..])) {
            anyhow::bail!("[message.{}]: '{0}' is already an event of the engine, choose another name", m.name);
        }
        Ok(Self { desc, plans, sorts, messages })
    }
    /// Plan der gemeinsamen Werte
    pub fn state(&self) -> &Plan {
        &self.plans[self.plans.len() - 1]
    }
    /// Die erste Regel, die passt
    pub fn sort_of(&self, e: &Entity) -> Option<usize> {
        self.sorts.iter().position(|s| s.is(e))
    }
    /// So weit ist ein Ding dieser Sorte höchstens zu sehen, Meter
    pub fn sight(&self, sort: usize) -> f32 {
        let far = |m: f32| if m > 0.0 { m } else { f32::INFINITY };
        // Wer es schon kennt, verliert es erst etwas weiter draußen
        far(self.plans[sort].range * 1.15).min(far(self.sorts[sort].sight))
    }
    /// Plätze für Mitspieler und dahinter für alle, die nur zusehen
    pub fn seats(&self) -> usize {
        self.desc.players + self.desc.watchers
    }
    pub fn roll(&self) -> bool {
        self.desc.model == Model::Rollback
    }
}
#[cfg(test)]
mod tests;

//! `net.toml`: was geteilt wird. Hier wird daraus, welche Felder welche Sorte Ding auf der Leitung hat.
use super::cells::{F, PARTS};
use crate::{assets::Assets, files, world::Entity};
use anyhow::{Context, Result, anyhow, ensure};
use serde::Deserialize;
use skald_net::share::{Kind, Plan};
use std::collections::BTreeMap;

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
    pub version: String,
    pub port: u16,
    pub directory: String,
    thing: BTreeMap<String, ThingDesc>,
    state: BTreeMap<String, String>,
    message: BTreeMap<String, MessageDesc>,
}
impl Default for NetDesc {
    fn default() -> Self {
        Self {
            model: Model::Server,
            players: 8,
            tick: 60,
            send: 30,
            budget: 64.0,
            buffer: 0.0,
            rewind: 200.0,
            delay: 1,
            window: 10,
            grace: 60.0,
            version: String::new(),
            port: PORT,
            directory: String::new(),
            thing: BTreeMap::new(),
            state: BTreeMap::new(),
            message: BTreeMap::new(),
        }
    }
}
pub const PORT: u16 = 7461;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThingDesc {
    #[serde(rename = "match")]
    fit: String,
    #[serde(default)]
    fields: BTreeMap<String, String>,
    send: Option<Vec<String>>,
    #[serde(default = "one")]
    priority: f32,
    #[serde(default = "far")]
    range: f32,
    #[serde(default, rename = "for")]
    whom: Whom,
    #[serde(default = "fine")]
    step: f32,
}
fn one() -> f32 {
    1.0
}
fn far() -> f32 {
    150.0
}
fn fine() -> f32 {
    0.004
}
/// Wer ein Ding sieht
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Whom {
    #[default]
    All,
    Owner,
    Team,
}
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
}
impl Default for MessageDesc {
    fn default() -> Self {
        Self { from: From::Server, args: vec![], rate: 10.0, reliable: true }
    }
}
#[derive(Clone, Debug)]
pub struct Message {
    pub name: String,
    pub from: From,
    pub args: Vec<Kind>,
    pub rate: f32,
    pub reliable: bool,
}
#[derive(Clone, Debug)]
enum Fit {
    Tag(String),
    Name(String),
    Model(String),
    Character(String),
}
impl Fit {
    fn parse(t: &str) -> Result<Self> {
        let (k, v) = t.split_once(':').unwrap_or(("", t));
        let v = v.trim().to_string();
        Ok(match k {
            "tag" => Self::Tag(v),
            "name" => Self::Name(v),
            "model" => Self::Model(v),
            "character" => Self::Character(v),
            _ => anyhow::bail!("match = \"{t}\": write \"tag:…\", \"name:…\", \"model:…\" or \"character:…\""),
        })
    }
    fn is(&self, e: &Entity) -> bool {
        match self {
            Self::Tag(t) => e.tags.contains(t),
            Self::Name(n) => e.name == *n,
            Self::Model(m) => e.model == *m,
            Self::Character(c) => e.char.as_ref().is_some_and(|k| k.name == *c),
        }
    }
}
/// Wie eine Sorte Ding auf der Leitung aussieht. Gehört zum Plan mit derselben Nummer
#[derive(Clone, Debug)]
pub struct Sort {
    fit: Fit,
    /// Nur Figuren, oder nur alles andere
    pub char: bool,
    pub whom: Whom,
    /// Feld jedes Teils der Engine
    pub parts: [Option<usize>; PARTS],
    /// Erstes eigenes Feld
    pub own: usize,
    /// Eigenes Feld `team`
    pub team: Option<usize>,
}
pub struct Rules {
    pub desc: NetDesc,
    /// Je Regel zwei: für Figuren und für alles andere. Am Ende die gemeinsamen Werte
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
        let desc: NetDesc = toml::from_str(t)?;
        let most = if desc.model == Model::Rollback { 8 } else { 64 };
        ensure!((1..=most).contains(&desc.players), "players = {}: possible are 1 to {most}", desc.players);
        ensure!((10..=240).contains(&desc.tick), "tick = {}: possible are 10 to 240", desc.tick);
        ensure!((5..=120).contains(&desc.send), "send = {}: possible are 5 to 120", desc.send);
        ensure!(desc.budget >= 4.0, "budget = {}: at least 4 kB per second are needed", desc.budget);
        ensure!((2..=30).contains(&desc.window), "window = {}: possible are 2 to 30", desc.window);
        ensure!(desc.delay <= 10, "delay = {}: possible are 0 to 10", desc.delay);
        ensure!(desc.thing.len() <= 100, "more than 100 [thing.…] entries");
        ensure!((0.0..=1000.0).contains(&desc.rewind), "rewind = {}: possible are 0 to 1000 ms", desc.rewind);
        if desc.model == Model::Rollback {
            ensure!(desc.tick >= 20, "tick = {}: model = \"rollback\" needs at least 20", desc.tick);
            let both = desc.message.iter().find(|m| m.1.from == From::Both);
            ensure!(
                both.is_none(),
                "[message.{}] from = \"both\" does not exist with model = \"rollback\"",
                both.unwrap().0
            );
        }
        let (mut plans, mut sorts) = (vec![], vec![]);
        for (name, d) in &desc.thing {
            let fit = Fit::parse(&d.fit).with_context(|| format!("[thing.{name}]"))?;
            for char in [true, false] {
                let (p, s) = d.layout(name, fit.clone(), char)?;
                (plans.push(p), sorts.push(s));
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
            Ok(Message { name: name.clone(), from: m.from, args, rate: m.rate, reliable: m.reliable })
        };
        let messages: Vec<_> = desc.message.iter().map(message).collect::<Result<_>>()?;
        ensure!(messages.len() < 1 << 10, "more than 1023 [message.…] entries");
        const TAKEN: [&str; 9] = ["join", "leave", "lost", "back", "player", "state", "field", "closed", "games"];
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
        self.sorts.iter().position(|s| s.char == e.char.is_some() && s.fit.is(e))
    }
    pub fn roll(&self) -> bool {
        self.desc.model == Model::Rollback
    }
}
impl ThingDesc {
    fn layout(&self, name: &str, fit: Fit, char: bool) -> Result<(Plan, Sort)> {
        let at = format!("[thing.{name}]");
        ensure!((0.0005..=1.0).contains(&self.step), "{at} step = {}: possible are 0.0005 to 1 m", self.step);
        let mut p = Plan::new(name);
        (p.priority, p.range) = (self.priority.max(0.01), self.range.max(0.0));
        p.add("figure", Kind::Bool);
        if let Some(s) = &self.send {
            for w in s {
                ensure!(F::WORDS.contains(&&w[..]), "{at} send: '{w}' is unknown. Possible: {:?}", F::WORDS);
            }
        }
        let mut parts = [None; PARTS];
        for f in F::ALL.iter().filter(|f| f.suits(char)) {
            if self.send.as_ref().is_none_or(|s| s.iter().any(|w| w == f.word())) {
                parts[*f as usize] = Some(p.add(f.name(), f.kind(self.step, char)));
            }
        }
        p.drift = parts[F::Pos as usize].zip(parts[F::Vel as usize]);
        let (own, mut team) = (p.fields.len(), None);
        for (n, t) in &self.fields {
            ensure!(!["owner", "figure"].contains(&&n[..]), "{at} fields: '{n}' already exists, choose another name");
            let k = p.add(n, kind(t, &format!("{at} fields.{n}"))?);
            team = team.or((n == "team").then_some(k));
        }
        ensure!(p.fields.len() < 200 && p.cells < 1000, "{at}: too many fields");
        ensure!(self.whom != Whom::Team || team.is_some(), "{at} for = \"team\" needs a field called 'team'");
        Ok((p, Sort { fit, char, whom: self.whom, parts, own, team }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mistakes_are_named() {
        let e = |t: &str| Rules::parse(t).err().map(|e| format!("{e:#}")).unwrap_or_default();
        assert!(e("playrs = 3").contains("playrs"));
        assert!(e("players = 65").contains("1 to 64"));
        assert!(e("model = \"rollback\"\nplayers = 9").contains("1 to 8"));
        assert!(e("[thing.a]\nmatch = \"hero\"").contains("tag:"));
        assert!(e("[thing.a]\nmatch = \"tag:x\"\nsend = [\"size\"]").contains("size"));
        assert!(e("[thing.a]\nmatch = \"tag:x\"\nfields = { h = \"0..\" }").contains("fields.h"));
        assert!(e("[thing.a]\nmatch = \"tag:x\"\nfor = \"team\"").contains("team"));
        assert!(e("[message.join]").contains("already"));
        let r = Rules::parse(
            "[thing.a]\nmatch = \"tag:x\"\nfields = { h = \"0..9\", team = \"a|b\" }\n[state]\nn = \"0..5\"",
        );
        let r = r.unwrap();
        assert_eq!((r.plans.len(), r.sorts.len(), r.state().fields.len()), (3, 2, 2));
        assert!(r.sorts[0].team == Some(r.sorts[0].own + 1) && r.plans[0].drift.is_some());
    }
}

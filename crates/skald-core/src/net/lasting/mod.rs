//! Eine Welt, die bleibt: Der Server sichert sie, während sie läuft, mit allen, die je darin waren, und findet nach
//! einem Neustart alles wieder. Leute erkennt er an ihrem Schlüssel (`skald_net::door::folk`), nicht an einem Passwort.
//!
//! Gesichert wird am Ende eines Schrittes, die Welt und die Leute zugleich. Der Schritt schreibt nur auf, was anders ist
//! (`save::Shot`), den Rest macht der Thread aus `disk`.
mod disk;
mod guests;
mod orders;
mod people;

pub(super) use orders::LONG;
pub use people::{Person, Rank, Spot};

use super::{Net, Player, Role};
use crate::{
    save::{Head, Remember},
    world::{Goto, World},
};
use anyhow::{Context, Result, bail, ensure};
use disk::{Den, Parcel};
use people::People;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use skald_net::{
    door::{RESTART, today},
    line::Time,
    relay::Code,
    secret::{Pair, random, spell},
};
use std::{
    cell::Cell,
    path::{Path, PathBuf},
};

/// `[world]` in `net.toml`
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorldDesc {
    /// Sekunden zwischen zwei Sicherungen
    pub every: f32,
}
impl Default for WorldDesc {
    fn default() -> Self {
        Self { every: 30.0 }
    }
}
/// Wie es mit dem Server weitergeht, wenn alles gesichert ist
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Halt {
    Stop,
    /// Gleich noch einmal. Die Leute warten darauf
    Restart,
}
/// Szene und Spielstand
pub type Begin = (String, Map<String, Value>);

pub struct Lasting {
    pub name: String,
    /// Fassung aus `[save]`, mit der sie gesichert wurde. `None`: Sie beginnt gerade erst
    pub version: Option<u32>,
    /// Sekunden, die sie lief, seit es sie gibt
    pub age: f64,
    /// So viele Sekunden stand sie vor diesem Start still
    pub away: f64,
    pub people: People,
    /// Wer noch nie hier war, kommt nicht herein
    pub shut: bool,
    pub(super) pair: Pair,
    /// Code ihres Raums. Er bleibt derselbe, damit ihn niemand noch einmal verschicken muss
    pub(super) room: Option<Code>,
    /// Sie steht auf der Platte, aber noch nicht hier
    pub begin: Option<Begin>,
    den: Den,
    /// Fassung der Spielstände und des Spiels
    pub edition: (u32, String),
    count: u64,
    seen: Option<Time>,
    /// Sekunden seit der letzten Sicherung
    since: f64,
    wanted: bool,
    /// Wer es sagt, wird Gastgeber. Gibt es schon einen, braucht es niemand
    claim: Option<String>,
}
impl Lasting {
    /// `edition`: `version` aus `[save]` und die Fassung des Spiels
    pub fn open(dir: &Path, edition: (u32, String)) -> Result<Self> {
        let (den, found) = Den::open(dir)?;
        let people = People::new(found.people);
        let no_host = people.iter().all(|p| p.1.rank < Rank::Host);
        let mut l = Self {
            name: den.dir().file_name().unwrap_or_default().to_string_lossy().into_owned(),
            version: None,
            age: 0.0,
            away: 0.0,
            people,
            shut: false,
            pair: found.pair,
            room: None,
            begin: None,
            den,
            edition,
            count: found.count,
            seen: None,
            since: 0.0,
            wanted: false,
            claim: no_host.then(|| spell(&random::<5>())),
        };
        if let Some(w) = found.world {
            let h = w.head;
            ensure!(
                h.version <= l.edition.0,
                "the world in {} was saved by a newer version of the game, update the game first",
                dir.display()
            );
            (l.version, l.age) = (Some(h.version), h.played);
            l.away = today().saturating_sub(h.when) as f64;
            l.shut = h.info.get("locked").and_then(Value::as_bool).unwrap_or(false);
            l.room = h.info.get("room").and_then(Value::as_str).and_then(Code::read).flatten();
            l.begin = Some((h.scene, w.store));
        }
        Ok(l)
    }
    /// Etwas darin stammt aus einer älteren Fassung der Spielstände
    pub fn is_old(&self) -> bool {
        let now = self.edition.0;
        self.version.is_some_and(|v| v < now) || self.people.iter().any(|p| p.1.version < now)
    }
    /// Damit wird, wer es als Befehl sagt, Gastgeber dieser Welt. `None`: Sie hat schon einen
    pub fn claim(&self) -> Option<&str> {
        self.claim.as_deref()
    }
    /// So viele Sekunden dauerte es zuletzt, sie auf die Platte zu schreiben. Das Spiel wartet darauf nicht
    pub fn took(&self) -> f64 {
        self.den.took()
    }
    fn pass(&mut self, now: Time) {
        let dt = now.saturating_sub(self.seen.unwrap_or(now)) as f64 / 1e6;
        self.seen = Some(now);
        self.age += dt;
        self.since += dt;
        // Eine Sicherung ging schief: Diese Leute stehen noch nicht auf der Platte
        if let Some((_, who)) = self.den.failed() {
            self.people.again(who);
        }
    }
}
/// Hier liegt eine Welt mit diesem Namen, die ein Skript öffnet
fn den_of(saves: Option<PathBuf>, name: &str) -> Result<PathBuf> {
    let good = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let ok = !name.is_empty() && name.len() <= 40 && name.chars().all(good);
    ensure!(ok, "world = \"{name}\": use up to 40 letters, digits, - and _");
    let dir = saves.context("this program keeps no saved games, so it cannot keep a world either")?;
    Ok(dir.join("worlds").join(name))
}
thread_local! {
    static TRIAL: Cell<bool> = const { Cell::new(false) };
}
/// Solange es lebt, öffnet hier niemand eine Welt: Ein geändertes Skript läuft zur Probe, das alte hält seine noch offen
pub struct Trial(());
impl Trial {
    pub fn begin() -> Self {
        TRIAL.set(true);
        Self(())
    }
}
impl Drop for Trial {
    fn drop(&mut self) {
        TRIAL.set(false);
    }
}
impl Net {
    /// Diese Welt soll bleiben. `name`: ein Ordner bei den Spielständen
    pub fn open_world(&mut self, name: &str) -> Result<()> {
        if self.is_busy() {
            bail!("net.host: this game already has a connection, call net.leave() first");
        }
        if TRIAL.get() {
            return Ok(());
        }
        let dir = den_of(self.memory.dir(), name)?;
        self.adopt_world(Lasting::open(&dir, self.edition.clone())?)
    }
    /// Von jetzt an gehört dieses Programm zu ihr
    pub fn adopt_world(&mut self, l: Lasting) -> Result<()> {
        if self.rules.roll() {
            bail!("a world that stays does not exist with model = \"rollback\": there no computer is the server");
        }
        self.lasting = Some(Box::new(l));
        Ok(())
    }
    /// Alle Mitspieler und ihre Figuren
    pub fn residents(&self) -> Vec<(u32, Option<u32>)> {
        self.players.iter().flatten().map(|p| (p.serial, p.figure)).collect()
    }
    /// Ist es Zeit zu sichern? `last`: Jetzt oder nie
    pub fn is_due(&mut self, last: bool) -> bool {
        let (now, every) = (self.now, self.rules.desc.world.every as f64);
        let serves = matches!(self.role, Role::Serve(_));
        let Some(l) = self.lasting.as_mut().filter(|l| serves && l.begin.is_none()) else { return false };
        if last {
            l.den.wait();
        }
        l.pass(now);
        last || (l.wanted || l.since >= every) && !l.den.is_busy()
    }
    /// Sichern, am Ende eines Schrittes. Vorher sagt das Skript, was von den Leuten bleiben soll
    pub fn keep_world(&mut self, w: &mut World) {
        let room = self.room().and_then(|r| r.code());
        let Some(l) = &mut self.lasting else { return };
        l.room = room.or(l.room);
        (l.since, l.wanted) = (0.0, false);
        l.count += 1;
        let shot = w.shot();
        let head = Head {
            slot: "world".into(),
            name: l.name.clone(),
            scene: shot.scene.clone(),
            played: l.age,
            when: today(),
            count: l.count,
            version: l.edition.0,
            game_version: l.edition.1.clone(),
            info: json!({ "locked": l.shut, "people": l.people.len(), "room": l.room.map(|r| r.to_string()) }),
            ..Default::default()
        };
        let people = l.people.changed();
        l.den.send(Parcel { head, shot, people });
    }
    /// Gleich nach dem Öffnen in einem laufenden Spiel: Gibt es diese Welt schon, geht es in ihr weiter
    pub fn begin_world(&mut self, w: &mut World) {
        self.keep_all(w);
        if let Some((scene, store)) = self.lasting.as_mut().and_then(|l| l.begin.take()) {
            w.goto = Some(Goto { scene, seam: None, store: Some(store) });
        }
    }
    /// Vor dem Skript der Szene: In einer Welt, die bleibt, bleibt auch, was in Szenen geschah, die gerade niemand sieht
    pub(super) fn keep_all(&self, w: &mut World) {
        if self.lasting.is_some() {
            w.memory.remember = Remember::All;
        }
    }
    /// Alles ist gesichert, der Server hört auf
    pub fn close_world(&mut self, halt: Halt) -> Result<()> {
        let now = self.now;
        if halt == Halt::Restart
            && let Some(s) = self.role.serve()
        {
            s.door.close(RESTART, &mut *s.line, now);
        }
        self.leave();
        let saved = self.lasting.take().map_or(Ok(()), |l| l.den.finish());
        self.players.iter_mut().flatten().for_each(|p| (p.who, p.rank) = (None, Rank::Player));
        saved.context("The world could not be saved, what happened since the save before is lost")
    }
    /// Wer einen Platz hat, unter seinem Schlüssel
    pub fn key_of(p: &Player) -> Option<String> {
        p.who.as_ref().map(|w| spell(w))
    }
}

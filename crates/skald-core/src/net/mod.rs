//! Zusammen spielen: verbindet `skald-net` mit der Welt. Ohne `net.toml` gibt es nichts davon.
//!
//! Ein Bild: Post lesen und Figuren bewegen (`before`), dann das Skript und der Schritt der Welt wie immer, danach der
//! Stand für alle (`after`). Skripte ruft `script/net.rs` auf, hier entsteht nur die Liste, was zu melden ist.
mod address;
mod alone;
mod cells;
mod deed;
mod follow;
mod heir;
mod lasting;
mod letters;
mod lobby;
mod mates;
mod memory;
mod moment;
mod open;
mod own;
mod party;
mod past;
mod players;
mod roll;
mod room;
mod rules;
mod serve;
mod stage;
mod stats;
mod voice;
mod walk;

pub use address::version;
pub use deed::Deed;
pub use lasting::{Begin, Halt, Lasting, Person, Rank, Spot, Trial};
pub use lobby::{Lobby, News};
pub use mates::{Hands, Lines, PersonOpts};
pub use open::{HostOpts, JoinOpts};
pub use party::{Member, Party, PartyOpts, Turn};
pub use past::{Past, Shot, Stand, ray};
pub use players::Player;
pub use roll::{Coming, Kept, Round, between};
pub use rules::{From, Message, Model, NetDesc, PORT, Rules};
pub use stage::{FINE, Live, Stage, plain, round};
pub use voice::To;
pub use walk::{Hush, Job};

use crate::{scene::EntityDesc, world::World};
use follow::Follow;
use mates::Mates;
use memory::Memory;
use serve::Serve;
use skald_net::{door::Pack, line::Time};
use skald_packages::Packages;
use std::{
    collections::{HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

pub enum Role {
    Alone,
    Serve(Box<Serve>),
    Follow(Box<Follow>),
    /// Alle rechnen alles, auch wer allein ist
    Roll(Box<Round>),
}
impl Role {
    pub fn serve(&mut self) -> Option<&mut Serve> {
        if let Role::Serve(s) = self { Some(s) } else { None }
    }
    pub fn follow(&mut self) -> Option<&mut Follow> {
        if let Role::Follow(f) = self { Some(f) } else { None }
    }
    pub fn roll(&mut self) -> Option<&mut Round> {
        if let Role::Roll(r) = self { Some(r) } else { None }
    }
}
/// Der Server ging, seine Dinge brauchen einen neuen Herrn
struct Orphan {
    /// Seine Beschreibungen
    kinds: Vec<Option<EntityDesc>>,
    /// Hier geht es für alle weiter, nicht nur für den Spieler an diesem Rechner
    heir: bool,
}
/// Woher die Zeit der Leitung kommt
enum Watch {
    Real(Instant),
    /// Eine gerechnete Leitung stellt sie selbst
    Set,
}
pub struct Net {
    pub rules: Arc<Rules>,
    /// Ordner des Spiels. An seinem Namen erkennen sich gleiche Spiele
    pub dir: PathBuf,
    pub game: String,
    pub version: u64,
    packs: Packages,
    brought: Vec<Pack>,
    pub scene: String,
    pub stage: Stage,
    pub players: Vec<Option<Player>>,
    /// In diesem Bild gegangen, für die Skripte noch zu sehen
    pub parted: Vec<(usize, Player)>,
    /// Platz des Spielers an diesem Bildschirm
    pub me: Option<usize>,
    /// Womit er spielt, und wer noch vor diesem Bildschirm sitzt
    pub mates: Mates,
    pub role: Role,
    /// Warum die letzte Verbindung endete
    pub(super) ended: Option<String>,
    pub deeds: Vec<Deed>,
    /// Mikrosekunden
    pub now: Time,
    watch: Watch,
    todo: VecDeque<walk::Todo>,
    hush: Option<walk::Hush>,
    /// Dinge der Szene, die der Server entfernt hat, und die davon, deren Zone hier noch fehlt
    lost: Vec<u32>,
    dead: HashSet<u32>,
    orphan: Option<Orphan>,
    /// Das Skript hat ein `net.move`
    pub moves: bool,
    /// Läuft gerade `net.move` für diese Figur?
    pub moving: Option<u32>,
    pub lobby: Lobby,
    /// Plätze, die nach einem Absturz noch auf dieses Programm warten
    memory: Memory,
    /// Das Skript will zusammen spielen, oder es gibt eine Verbindung. Sonst geschieht hier in keinem Bild etwas
    pub awake: bool,
    /// Der Spieler hier will reden, wer jemanden hört, und was gerade gesagt wurde
    pub talks: bool,
    pub speak_to: To,
    pieces: Vec<voice::Piece>,
    /// Ein Schritt, den es schon gab, wird noch einmal gerechnet
    pub replaying: bool,
    /// Die Welt bleibt, auch wenn dieses Programm endet
    pub lasting: Option<Box<Lasting>>,
    /// Fassung der Spielstände und des Spiels
    edition: (u32, String),
    /// Der Server soll aufhören, und ob ein Befehl das verlangen darf
    pub halt: Option<Halt>,
    pub can_halt: bool,
}
impl Net {
    /// Für eine Welt, deren Skript noch nicht lief. Der Spieler hier ist allein auf seinem eigenen Server
    pub fn new(rules: Arc<Rules>, dir: &Path, packs: &Packages, w: &mut World) -> Self {
        let mut n = Self {
            stage: Stage::new(&rules, w, true),
            players: (0..rules.seats()).map(|_| None).collect(),
            parted: vec![],
            game: dir.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            dir: dir.into(),
            version: 0,
            packs: packs.clone(),
            brought: vec![],
            scene: w.scene_name.clone(),
            me: Some(0),
            mates: Mates::default(),
            role: Role::Alone,
            ended: None,
            deeds: vec![Deed::Join(0)],
            now: 0,
            watch: Watch::Real(Instant::now()),
            todo: VecDeque::new(),
            hush: None,
            lost: vec![],
            dead: HashSet::new(),
            orphan: None,
            moves: false,
            moving: None,
            lobby: Lobby::default(),
            memory: Memory::new(w.saves.clone()),
            awake: false,
            talks: false,
            speak_to: rules.desc.voice.unwrap_or_default().to,
            pieces: vec![],
            replaying: false,
            lasting: None,
            edition: (w.save_info.version, w.game_version.clone()),
            halt: None,
            can_halt: false,
            rules,
        };
        if n.rules.roll() {
            // Der Spieler hier kommt mit seiner ersten Eingabe, wie jeder andere auch
            n.role = Role::Roll(Box::new(Round::new(n.players.len(), n.rules.desc.window)));
            n.enter_round(w);
        } else {
            n.players[0] = Some(Player::new("Player 1"));
        }
        n
    }
    /// Entscheidet dieses Programm?
    pub fn leads(&self) -> bool {
        !matches!(&self.role, Role::Follow(f) if f.here.is_some())
    }
    pub fn online(&self) -> bool {
        match &self.role {
            Role::Alone => false,
            Role::Serve(_) => true,
            Role::Follow(f) => f.here.is_some(),
            Role::Roll(r) => r.online(),
        }
    }
    /// Zeit einer gerechneten Leitung
    pub fn set_time(&mut self, now: Time) {
        (self.watch, self.now) = (Watch::Set, now);
    }
    /// Die nächste Szene steht, ihr Skript beginnt gleich
    pub fn enter(&mut self, w: &mut World) {
        self.keep_all(w);
        if self.rules.roll() {
            return self.enter_round(w);
        }
        self.scene = w.scene_name.clone();
        // Reden zu wollen gilt für das Skript, das es sagte
        (self.talks, self.moves) = (false, false);
        self.arrive();
        let lead = self.leads();
        self.stage = self.stage.go_on(w, lead);
        self.todo.clear();
        self.deeds.clear();
        self.lost.clear();
        self.dead.clear();
        self.players.iter_mut().flatten().for_each(|p| (p.figure, p.watching) = (None, None));
        if lead {
            // Wer schon da war, braucht auch hier eine Figur
            let here = self.seats().filter(|(k, p)| self.is_local(*k) || p.bot).map(|p| Deed::Join(p.0));
            self.deeds = here.collect();
        }
        match &mut self.role {
            Role::Serve(s) => {
                s.fresh();
                // Bis ihre Szene steht, sind Gäste nicht da
                let here = self.locals();
                let guests = self.players.iter_mut().enumerate().filter(|(k, _)| here.iter().all(|l| l.0 != *k));
                guests.filter_map(|p| p.1.as_mut()).filter(|p| !p.bot).for_each(|p| p.here = false);
                self.begin_all();
            }
            Role::Follow(f) if f.here.is_some() => {
                f.fresh();
                self.refresh_mates();
                self.tell_ready();
                let here = self.players.iter().enumerate().filter(|p| p.1.is_some());
                self.deeds.extend(here.map(|(k, p)| Deed::Player(k, true, p.as_ref().map_or(0, |p| p.serial))));
            }
            _ => {}
        }
    }
    fn clock(&mut self) {
        if let Watch::Real(t) = self.watch {
            self.now = t.elapsed().as_micros() as u64 + 1_000_000;
        }
    }
    /// Wo auf dem Server die Figuren der Spieler stehen
    fn guests(&self, w: &World) -> Vec<glam::Vec3> {
        if !matches!(self.role, Role::Serve(_)) {
            return vec![];
        }
        self.players.iter().flatten().filter_map(|p| w.get(p.figure?)).map(|e| e.pos).collect()
    }
    /// Beginn eines Bildes, nach `World::begin`
    pub fn before(&mut self, w: &mut World) {
        self.clock();
        w.blind = self.me.is_none() && self.mates.list.is_empty() && matches!(self.role, Role::Serve(_));
        w.panes.follows = !self.leads();
        w.panes.guests = self.guests(w);
        self.bury(w);
        self.parted.clear();
        self.players.iter_mut().flatten().for_each(|p| (p.fresh, p.spent) = (0, 0));
        self.look();
        let dt = w.input.dt.clamp(0.0, 0.05);
        self.stage.secs += dt as f64;
        self.hear_guests(w.dt);
        self.hear_host();
        self.hear_mates();
        self.voices(w);
        if !self.leads() {
            self.mirror(w);
        }
        self.inherit(w);
        self.plan(w);
    }
    /// Ende eines Bildes
    pub fn after(&mut self, w: &mut World) {
        if self.leads() {
            self.stage.adopt(w);
        }
        self.tell_changes(w);
        self.serve(w);
        self.send(w);
    }
}

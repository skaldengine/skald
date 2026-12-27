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
mod port;
mod rest;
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
pub use memory::Memory;
use serve::Serve;
use skald_net::{door::Pack, line::Time};
use skald_packages::Packages;
use skald_work::Instant;
use std::{
    collections::{HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::Arc,
};

pub enum Role {
    Alone,
    Serve(Box<Serve>),
    Follow(Box<Follow>),
    Roll(Box<Round>),
}
impl Role {
    pub fn serve(&mut self) -> Option<&mut Serve> {
        match self {
            Role::Serve(s) if !crate::FLAT => Some(s),
            _ => None,
        }
    }
    pub fn follow(&mut self) -> Option<&mut Follow> {
        match self {
            Role::Follow(f) if !crate::FLAT => Some(f),
            _ => None,
        }
    }
    pub fn roll(&mut self) -> Option<&mut Round> {
        if let Role::Roll(r) = self { Some(r) } else { None }
    }
}
struct Orphan {
    kinds: Vec<Option<EntityDesc>>,
    heir: bool,
}
enum Watch {
    Real(Instant),
    Set,
}
pub struct Net {
    pub rules: Arc<Rules>,
    pub dir: PathBuf,
    pub game: String,
    pub version: u64,
    packs: Packages,
    brought: Vec<Pack>,
    pub scene: String,
    brings: Vec<String>,
    pub stage: Stage,
    pub players: Vec<Option<Player>>,
    pub parted: Vec<(usize, Player)>,
    pub me: Option<usize>,
    pub mates: Mates,
    pub role: Role,
    pub(super) ended: Option<String>,
    pub deeds: Vec<Deed>,
    pub now: Time,
    watch: Watch,
    todo: VecDeque<walk::Todo>,
    hush: Option<walk::Hush>,
    lost: Vec<u32>,
    dead: HashSet<u32>,
    orphan: Option<Orphan>,
    pub moves: bool,
    pub moving: Option<u32>,
    pub lobby: Lobby,
    memory: Memory,
    pub awake: bool,
    pub talks: bool,
    pub speak_to: To,
    pieces: Vec<voice::Piece>,
    pub replaying: bool,
    pub lasting: Option<Box<Lasting>>,
    edition: (u32, String),
    pub halt: Option<Halt>,
    pub can_halt: bool,
}
impl Net {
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
            brings: w.scene.brought.clone(),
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
            n.role = Role::Roll(Box::new(Round::new(n.players.len(), n.rules.desc.window)));
            n.enter_round(w);
        } else {
            n.players[0] = Some(Player::new("Player 1"));
        }
        n
    }
    pub fn leads(&self) -> bool {
        crate::FLAT || !matches!(&self.role, Role::Follow(f) if f.here.is_some())
    }
    pub fn online(&self) -> bool {
        match &self.role {
            Role::Alone => false,
            Role::Serve(_) => true,
            Role::Follow(f) => f.here.is_some(),
            Role::Roll(r) => r.online(),
        }
    }
    pub fn set_time(&mut self, now: Time) {
        (self.watch, self.now) = (Watch::Set, now);
    }
    pub fn enter(&mut self, w: &mut World) {
        self.keep_all(w);
        if self.rules.roll() {
            return self.enter_round(w);
        }
        (self.scene, self.brings) = (w.scene_name.clone(), w.scene.brought.clone());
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
            let here = self.seats().filter(|(k, p)| self.is_local(*k) || p.bot).map(|p| Deed::Join(p.0));
            self.deeds = here.collect();
        }
        match &mut self.role {
            Role::Serve(s) => {
                s.fresh();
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
    fn guests(&self, w: &World) -> Vec<glam::Vec3> {
        if !matches!(self.role, Role::Serve(_)) {
            return vec![];
        }
        self.players.iter().flatten().filter_map(|p| w.get(p.figure?)).map(|e| e.pos).collect()
    }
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
    pub fn after(&mut self, w: &mut World) {
        if self.leads() {
            self.stage.adopt(w);
        }
        self.tell_changes(w);
        self.serve(w);
        self.send(w);
    }
}

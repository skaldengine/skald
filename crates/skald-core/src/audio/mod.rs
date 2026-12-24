//! Ton des Spiels: Aus Aufträgen der Skripte, Quellen der Szene und dem Raum um die Kamera werden Aufträge an den
//! Mischer (`skald-sound`). Ändert nie etwas an der Welt, das Spiel läuft mit und ohne Ton gleich.
//! Dateien: `games/<spiel>/sounds/<name>.wav` oder `cache/art/sounds/<name>.wav`, dazu `sound.toml` und `music/`.
mod bed;
mod blend;
mod bodies;
pub mod book;
mod bus;
mod emit;
mod hear;
mod item;
mod music;
mod pass;
mod play;
mod rank;
mod ready;
mod shape;
mod signs;
mod state;
mod talk;
mod tape;
mod voice;

pub use bus::{Bus, devices, microphones};
pub use signs::{Sign, signs};
pub use skald_sound::{RATE, mixer::Speakers};
pub use tape::Tape;

use crate::{
    files,
    scene::Rng,
    world::{AudioCmd, World},
};
use anyhow::Result;
use book::Book;
use hear::Ear;
use item::{Item, Owner};
use skald_sound::{
    Board, Library, Target,
    mixer::{Back, Msg, SpaceSet},
};
use std::{
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    sync::Arc,
};

pub struct Audio {
    board: Board,
    lib: Library,
    book: Arc<Book>,
    /// Ohne Lautsprecher: Jeder Klang muss sofort da sein
    tape: bool,
    items: Vec<Item>,
    next: u32,
    /// Fassungen, die noch nicht dran waren
    bags: HashMap<String, play::Bag>,
    /// Wann ein Klang zuletzt begann
    last: HashMap<String, f32>,
    clock: f32,
    rng: Rng,
    ear: Ear,
    emit: emit::Field,
    beds: bed::Beds,
    bodies: bodies::Bodies,
    blend: blend::Blend,
    music: music::Player,
    talk: talk::Talk,
    /// Datei der letzten Sprachaufnahme
    spoken: Option<String>,
    values: BTreeMap<String, f32>,
    scene: String,
    missing: Vec<String>,
}

impl Audio {
    /// Ohne Ausgabegerät läuft alles stumm, bis eines da ist. `None` nur, wenn das System keinen Thread hergibt.
    /// `device`: Name aus [`devices`]
    pub fn open(dirs: &[PathBuf], device: &str) -> Option<Self> {
        match Self::new(dirs, Target::Device(None, bus::plain(device).into())) {
            Ok(a) => Some(a),
            Err(e) => {
                log::warn!("No sound: {e:#}");
                None
            }
        }
    }
    /// Ohne Lautsprecher, [`Audio::record`] holt den Ton ab
    pub fn tape(dirs: &[PathBuf]) -> Result<Self> {
        Self::tape_for(dirs, Speakers::Stereo)
    }
    pub fn tape_for(dirs: &[PathBuf], s: Speakers) -> Result<Self> {
        Self::new(dirs, Target::Tape(s))
    }
    fn new(dirs: &[PathBuf], to: Target) -> Result<Self> {
        let tape = matches!(to, Target::Tape(_));
        let mut a = Self {
            board: Board::open(to)?,
            lib: Library::new(|p| files::read(p)),
            book: Arc::default(),
            tape,
            items: vec![],
            next: 1,
            bags: HashMap::new(),
            last: HashMap::new(),
            clock: 0.0,
            rng: Rng(0x50_4E_44),
            ear: Ear::default(),
            emit: Default::default(),
            beds: Default::default(),
            bodies: Default::default(),
            blend: Default::default(),
            music: Default::default(),
            talk: Default::default(),
            spoken: None,
            values: BTreeMap::new(),
            scene: String::new(),
            missing: vec![],
        };
        a.load(dirs);
        Ok(a)
    }
    /// Alle Klänge und `sound.toml` (neu) laden. Gibt es einen Namen in mehreren Ordnern, zählt der erste.
    pub fn load(&mut self, dirs: &[PathBuf]) {
        let all: Vec<_> = dirs.iter().map(files::list).collect();
        self.lib.fill(&all);
        if !self.tape {
            self.lib.order_all();
        }
        self.bags.clear();
        self.missing.clear();
        let book = dirs.first().and_then(|d| d.parent()).map_or_else(|| Ok(Book::default()), Book::read);
        match book {
            Ok(b) => self.set_book(Arc::new(b)),
            Err(e) => log::error!("{e:#}"),
        }
    }
    fn set_book(&mut self, b: Arc<Book>) {
        self.book = b;
        let m = &self.book.master;
        self.board.send(Msg::Buses(self.book.desk.buses.clone()));
        self.board.send(Msg::Master(skald_sound::gain(m.peak), m.loudness));
        if !self.tape && m.output.is_some() {
            self.board.set_speakers(m.output);
        }
        for i in &mut self.items {
            i.adopt(&self.book);
        }
        self.blend.renew(&self.book);
        self.music.renew(&self.book, &mut self.board);
    }
    pub fn names(&self) -> Vec<String> {
        self.lib.names().cloned().collect()
    }
    /// Der Ton der nächsten Sekunden, die Kanäle im Wechsel, [`RATE`] Abtastungen je Sekunde und Kanal.
    /// Leer, wenn er aus den Lautsprechern kommt.
    pub fn record(&mut self, secs: f32) -> Vec<f32> {
        if self.tape { self.board.record((secs * RATE as f32).round() as usize) } else { vec![] }
    }
    /// Ohne Lautsprecher?
    pub fn is_tape(&self) -> bool {
        self.tape
    }
    pub fn channels(&self) -> usize {
        self.board.speakers().channels()
    }
    /// Einmal pro Bild: Befehle der Skripte ausführen und alles an die Kamera anpassen.
    pub fn update(&mut self, w: &mut World) {
        let dt = w.input.dt.clamp(0.0, 0.25);
        self.clock += dt;
        // Nach einer Änderung an `sound.toml` kommt mit der neuen Welt auch das neue Pult
        if w.book.print != self.book.print {
            self.set_book(w.book.clone());
        }
        self.lib.poll();
        self.collect();
        if self.scene != w.scene_name {
            self.scene.clone_from(&w.scene_name);
            self.leave_scene();
        }
        self.ear = self.ear.at(w, dt);
        for c in std::mem::take(&mut w.audio) {
            self.obey(c, w);
        }
        self.run_talk(w, dt);
        self.measure(w);
        self.run_emitters(w);
        self.run_beds(w, dt);
        self.run_bodies(w, dt);
        self.see_files();
        self.move_items(w, dt);
        self.rank(w);
        self.run_space(w);
        self.run_blend(w, dt);
        self.music.run(&mut self.board, &mut self.lib, self.tape);
    }
    /// Was der Mischer nicht mehr braucht. Erst hier wird Speicher frei
    fn collect(&mut self) {
        while let Some(b) = self.board.back() {
            match b {
                Back::Done(v) => self.ended(v.id),
                Back::Used(p) => self.music.used(p),
                _ => {}
            }
        }
    }
    fn obey(&mut self, c: AudioCmd, w: &World) {
        match c {
            AudioCmd::Play { name, how } => self.play(&name, &how, w),
            AudioCmd::Hit { what, surface, force, how } => self.hit(&what, &surface, force, &how, w),
            AudioCmd::Loop { key, vol, fade, .. } if vol <= 0.0 => {
                self.items.iter_mut().filter(|i| i.is_key(&key) && !i.leaving).for_each(|i| i.leave(fade));
            }
            AudioCmd::Loop { key, name, vol, fade, how } if how.outside => {
                self.surround([false, true].map(|gap| Owner::Air(key.clone(), gap)), &name, vol, fade, &how, w)
            }
            AudioCmd::Loop { key, name, vol, fade, how } => self.keep(Owner::Key(key), &name, vol, fade, &how, w),
            AudioCmd::Voice { file, pos, vol } => self.speak(&file, pos, vol, w),
            AudioCmd::VoiceStop => self.stop(&Owner::Voice, voice::CUT),
            AudioCmd::Snapshot { name, weight, fade } => self.blend.want(&self.book, &name, weight, fade),
            AudioCmd::Value { name, value } if value.is_finite() => drop(self.values.insert(name, value)),
            AudioCmd::Value { name, .. } => self.tell(format!("audio:set(\"{name}\") did not get a number")),
            AudioCmd::Music(t) => self.music.tell(t, &self.book, &mut self.board, &mut self.lib, self.tape),
            AudioCmd::Pass { shift, ids } => self.pass(shift, &ids),
            AudioCmd::Cut { loaded } => self.cut(loaded),
            AudioCmd::StopAll { fade } => self.silence(fade),
        }
    }
    /// Werte, die die Engine selbst kennt
    fn measure(&mut self, w: &World) {
        let deep = w.water.at(self.ear.pos.x, self.ear.pos.z).map_or(0.0, |s| (s.y - self.ear.pos.y).max(0.0));
        let open = w.acoustics.as_ref().map_or(1.0, |a| a.room.open);
        for (n, v) in [("wind", w.scene.env.wind), ("open", open), ("depth", deep)] {
            match self.values.get_mut(n) {
                Some(x) => *x = v,
                None => drop(self.values.insert(n.into(), v)),
            }
        }
    }
    fn run_space(&mut self, w: &World) {
        let hall = w.acoustics.as_ref().map_or_else(hear::plain_hall, |a| hear::hall(&a.room, &self.ear));
        self.board.send(Msg::Space(SpaceSet { hall, cut: w.cut && w.moved.is_none() }));
    }
    /// Alles ausblenden, auch die Musik
    pub fn silence(&mut self, fade: f32) {
        self.items.iter_mut().filter(|i| i.looped).for_each(|i| i.leave(fade));
        self.music.stop(&mut self.board, fade);
        self.emit.clear();
        self.beds.clear();
        self.bodies.clear();
    }
    /// Gesamtlautstärke, z. B. 0 wenn das Fenster im Hintergrund ist.
    pub fn volume(&mut self, v: f32) {
        self.board.send(Msg::Volume(v, 0.3));
    }
    /// Ausgabe wählen, `None` = was zum Gerät passt
    pub fn set_output(&mut self, s: Option<Speakers>) {
        self.board.set_speakers(s);
    }
}

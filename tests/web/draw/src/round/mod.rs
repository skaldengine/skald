mod home;
mod keys;

use home::Home;
pub use keys::Keys;

use anyhow::{Context, Result, ensure};
use serde_json::json;
use skald_asset::Format;
use skald_core::{
    assets::Assets,
    audio::Audio,
    files::{
        self, Bytes, Pack, Packs, Workspace,
        user::{self, Shelf},
    },
    input::Action,
    script::Game,
};
use skald_render::{Look, SNAP, View};
use std::{
    io::{Error, ErrorKind},
    path::Path,
    sync::Arc,
};

pub const HOME: &str = "/skald";

struct Memory(Vec<u8>);
impl Bytes for Memory {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> std::io::Result<()> {
        let from = self.0.get(at as usize..).and_then(|rest| rest.get(..out.len()));
        out.copy_from_slice(from.ok_or_else(|| Error::from(ErrorKind::UnexpectedEof))?);
        Ok(())
    }
}

pub struct Round {
    a: Assets,
    game: Game,
    home: Home,
    audio: Option<Audio>,
    pub keys: Keys,
    pub look: Look,
}
impl Round {
    pub fn open(pack: Vec<u8>) -> Result<Self> {
        user::on(Box::new(Shelf::new([], |_| {})));
        let packs = Packs::join(Path::new(HOME), vec![Pack::from_bytes("game.skp", Arc::new(Memory(pack)))?])?;
        let name = |n: &String| Some(n.strip_prefix("games/")?.strip_suffix("/game.toml")?.to_string());
        let name = packs.iter().find_map(|(n, _)| name(n)).context("There is no game in this file.")?;
        files::mount(packs)?;
        files::finish();
        Self::begin(&name)
    }
    pub fn begin(name: &str) -> Result<Self> {
        let mut a = Assets::open(&Workspace::flat(HOME), name)?;
        let models = a.all_models()?;
        a.load_infos(&models)?;
        let (home, store) = Home::open(&mut a);
        let game = Game::new(&a, &a.info.start, store)?;
        let mut audio = Audio::tape(&a.sounds())?;
        audio.volumes(&a.desk.settings.volumes(), false);
        let look = a.desk.settings.look(false);
        Ok(Self { a, game, home, audio: Some(audio), keys: Keys::default(), look })
    }
    pub fn font(&self) -> Result<([u32; 2], Vec<u8>)> {
        let font = self.a.cook.table("font", Format::R8)?;
        ensure!(font.format == Format::R8, "The font is packed as {:?}.", font.format);
        Ok(([font.size[0], font.size[1]], font.data))
    }
    pub fn step(&mut self, dt: f32, out: [u32; 2]) -> Result<()> {
        if self.waits() {
            return Ok(());
        }
        let input = {
            let w = self.game.world.borrow();
            self.keys.take(dt, &w.desk.settings, w.desk.cursor)
        };
        self.game.tick(&self.a, input, out)?;
        let mut w = self.game.world.borrow_mut();
        w.stamps.clear();
        w.quit = false;
        match &mut self.audio {
            Some(a) => a.update(&mut w),
            None => w.audio.clear(),
        }
        if w.desk.settings.saved != self.a.desk.settings.saved {
            self.a.desk.settings.saved = w.desk.settings.saved.clone();
            self.look = w.desk.settings.look(false);
            self.audio.iter_mut().for_each(|a| a.volumes(&w.desk.settings.volumes(), false));
        }
        self.home.tend(&self.a, &mut w, dt)
    }
    pub fn finger(&mut self, at: [f32; 2]) {
        let cursor = self.game.world.borrow().desk.cursor;
        self.keys.finger(at, cursor, self.in_menu());
    }
    pub fn in_menu(&self) -> bool {
        let w = self.game.world.borrow();
        w.desk.cursor && w.desk.seized
    }
    pub fn thumbs(&self) -> String {
        let w = self.game.world.borrow();
        let s = &w.desk.settings;
        let one = |a: &&Action| json!({"action": a.name, "label": a.on_button(s.language())});
        let buttons: Vec<_> = s.actions.buttons().iter().map(one).collect();
        json!({"stick": s.actions.has_stick(), "buttons": buttons}).to_string()
    }
    pub fn waits(&self) -> bool {
        self.game.stands_still()
    }
    pub fn lacks(&self) -> Option<String> {
        self.game.lacks()
    }
    pub fn keep(&mut self) -> Result<()> {
        self.home.keep(&self.a, &mut self.game.world.borrow_mut())
    }
    pub fn wants_picture(&self) -> Option<String> {
        self.game.world.borrow_mut().snap.take()
    }
    pub fn picture(&self, slot: &str, px: Vec<u8>) {
        self.a.saves.set_picture(slot, SNAP, px);
    }
    pub fn view(&self, out: [u32; 2]) -> View {
        let w = self.game.world.borrow();
        View { flat: w.flat_view(None, 1.0, out), ..w.view(&Default::default(), &Default::default()) }
    }
    pub fn sound(&mut self, points: usize) -> Vec<f32> {
        let secs = points as f32 / skald_core::audio::RATE as f32;
        self.audio.as_mut().map_or_else(Vec::new, |a| a.record(secs))
    }
    pub fn again(&mut self, bot: Option<&str>) -> Result<()> {
        self.game = Game::new(&self.a, &self.a.info.start, Default::default())?;
        self.game.set_bot(&self.a, bot)
    }
    pub fn said(&self) -> Option<String> {
        self.game.world.borrow().store.get("_test").map(|t| t.to_string())
    }
    pub fn ask(&mut self, code: &str) -> Result<String> {
        self.game.eval(code)
    }
}

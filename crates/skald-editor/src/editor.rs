use crate::{
    docs::Docs,
    keys::Keys,
    library::Library,
    log::Log,
    prefs::Prefs,
    preview::Preview,
    prompt::Prompt,
    question::Question,
    select::Selection,
    sync::Sync,
    toast::Toasts,
    viewport::{Look, tools},
};
use skald_core::files::Workspace;
use skald_core::{assets::Assets, script::Game, world::World};
use skald_edit::Item;
use skald_gpu::Gpu;
use skald_render::{EditView, Grid, MARK_AGENT, MARK_HOVER, MARK_PRIMARY, MARK_SELECTED, Picked, Renderer};
use std::{collections::HashMap, path::PathBuf, sync::Arc};

pub struct Live<'a> {
    pub a: &'a mut Assets,
    pub r: Option<&'a mut Renderer>,
    pub gpu: Option<&'a Arc<Gpu>>,
    pub game: &'a mut Game,
}

pub struct Cx<'a> {
    pub ed: &'a mut Editor,
    pub live: Option<Live<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Scene(String),
    Rebuild,
    Stock,
    Materials,
    Shaders,
    Cook(String),
    Play(crate::play::Start),
    Pause(bool),
    Step(u32),
    Rewind(f32),
    Go(skald_core::script::debug::Go),
    Again,
    Stop,
    Code(String),
    Listen(String),
    NewWindow(String),
    Project(Option<PathBuf>),
    Quit,
}

pub struct Editor {
    pub root: Workspace,
    pub game: String,
    pub docs: Docs,
    pub select: Selection,
    pub parts: crate::inspector::parts::Parts,
    pub sync: Sync,
    pub tabs: crate::tabs::Tabs,
    pub album: crate::history::Album,
    pub review: crate::review::Pending,
    pub library: Library,
    pub preview: Preview,
    pub problem: Option<String>,
    pub clip: String,
    pub copied: Option<String>,
    pub clip_at: crate::inside::Frame,
    pub values: Vec<(String, skald_edit::Value)>,
    pub prompt: Option<Prompt>,
    pub import: crate::import::Import,
    pub question: Option<Question>,
    pub naming: crate::naming::Naming,
    pub editing: Option<egui::Id>,
    pub prefs: Prefs,
    pub keys: Keys,
    pub log: Log,
    pub toasts: Toasts,
    pub look: Look,
    pub play: crate::play::Play,
    pub together: crate::together::Together,
    pub stats: Stats,
    pub palette: Option<crate::shell::Palette>,
    pub seek: Option<(&'static str, String)>,
    pub show: crate::shell::Wishes,
    pub pictures: crate::pictures::Pictures,
    pub sequence: crate::sequence::Sequence,
    pub story: crate::story::Story,
    pub data: crate::data::Data,
    pub code: crate::code::Code,
    pub debug: crate::debug::Debug,
    pub material: crate::material::Open,
    pub shaders: crate::shaders::Shaders,
    pub effects: crate::effects::Open,
    pub clips: crate::clips::Clips,
    pub flat: crate::flat2d::Flat,
    pub screens: crate::screens::Screens,
    pub bots: crate::bots::Bots,
    pub sound: crate::sound::Sound,
    pub player: crate::player::Player,
    pub moves: crate::graph::sheet::Sheet,
    pub profile: crate::profile::Profile,
    pub manual: Option<String>,
    pub tour: Option<crate::tour::Tour>,
    pub projects: crate::projects::Menu,
    asks: Vec<Ask>,
    queue: Vec<crate::buttons::Target>,
}

#[derive(Clone, Default, Debug)]
pub struct Stats {
    pub fps: f32,
    pub gpu_ms: f32,
    pub cpu_ms: f32,
    pub ui_ms: f32,
    pub wait_ms: f32,
    pub memory: [u64; 2],
    pub scopes: Vec<(String, f32)>,
}

impl Editor {
    pub fn new(root: Workspace, game: &str) -> Self {
        let dir = root.join("cache/editor");
        Self {
            prefs: Prefs::load(dir.join("prefs.toml")),
            keys: Keys::load(dir.join("keys.toml"), skald_files::personal::notes().join("keys")),
            look: Look::load(&dir.join(game)),
            log: Log::default(),
            toasts: Toasts::default(),
            play: Default::default(),
            together: Default::default(),
            stats: Stats::default(),
            palette: None,
            seek: None,
            show: Default::default(),
            pictures: Default::default(),
            sequence: Default::default(),
            story: Default::default(),
            data: Default::default(),
            code: Default::default(),
            debug: Default::default(),
            material: Default::default(),
            shaders: Default::default(),
            effects: Default::default(),
            clips: Default::default(),
            flat: Default::default(),
            screens: Default::default(),
            bots: Default::default(),
            sound: Default::default(),
            player: Default::default(),
            moves: Default::default(),
            profile: Default::default(),
            manual: None,
            tour: None,
            projects: Default::default(),
            asks: vec![],
            queue: vec![],
            game: game.into(),
            docs: Docs::new(&root, game),
            select: Selection::default(),
            parts: Default::default(),
            sync: Sync::default(),
            tabs: Default::default(),
            album: Default::default(),
            review: crate::review::Pending::load(
                skald_files::personal::notes().join("agents.toml"),
                dir.join(game).join("proposals"),
            ),
            preview: Preview::default(),
            library: Library::new(dir.join(game).join("thumbs")),
            problem: None,
            clip: String::new(),
            copied: None,
            clip_at: Default::default(),
            values: vec![],
            prompt: None,
            import: Default::default(),
            question: None,
            naming: Default::default(),
            editing: None,
            root,
        }
    }
    pub fn dir(&self) -> PathBuf {
        self.root.join("cache/editor").join(&self.game)
    }
    pub fn ask(&mut self, a: Ask) {
        if matches!(a, Ask::Play(_) | Ask::Scene(_) | Ask::Project(_)) {
            self.stop_looking();
        }
        if !self.asks.contains(&a) {
            self.asks.push(a);
        }
    }
    pub fn find_in(&mut self, panel: &'static str, text: &str) {
        self.seek = Some((panel, text.into()));
        self.show.push(panel.into());
    }
    pub fn sought(&mut self, panel: &str) -> Option<String> {
        self.seek.take_if(|s| s.0 == panel).map(|s| s.1)
    }
    pub fn asked(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }
    pub fn run(&mut self, id: &str) {
        match crate::buttons::targets().find(|t| t.id() == id) {
            Some(t) => self.queue.push(t),
            None => log::warn!("The editor has no command '{id}'"),
        }
    }
    pub fn edit_view(&mut self) -> EditView {
        let l = &mut self.look;
        let axis = l.side.map_or(1, |s| s.axis()) as u32;
        let cell = self.prefs.snap_move.max(0.1);
        let grid = l.show.grid.then_some(Grid { axis, at: 0.0, cell, strength: 0.75 });
        let pick = l.pick.take();
        let marks = if l.show.outline { self.marks() } else { HashMap::new() };
        EditView { marks, grid, pick }
    }
    pub(crate) fn marks(&self) -> HashMap<u32, u32> {
        let mut m: HashMap<u32, u32> = HashMap::new();
        let mut add = |i: Item, k: u32| self.docs.map.ids(i).into_iter().for_each(|id| *m.entry(id).or_default() |= k);
        self.sync.foreign.keys().for_each(|t| add((*t).into(), MARK_AGENT));
        let first = self.select.primary();
        let part = self.part_ids();
        for i in self.select.items() {
            let lead = Some(*i) == first && part.is_empty();
            add(*i, if lead { MARK_SELECTED | MARK_PRIMARY } else { MARK_SELECTED });
        }
        self.select.hover.into_iter().for_each(|i| add(i, MARK_HOVER));
        part.into_iter().for_each(|id| *m.entry(id).or_default() |= MARK_PRIMARY);
        m
    }
    pub fn picked(&mut self, p: Picked, w: &World) {
        let free = |i: &Item| !self.select.is_locked(*i);
        let one = p.id.and_then(|id| self.docs.item_of(id, w)).filter(free);
        match p.tag {
            tools::HOVER => self.select.hover = one,
            tools::CLICK => {
                self.part_clicked(one, p.id);
                let one = self.deeper(one, p.id).filter(|i| !self.select.is_locked(*i));
                self.select.click(one, false);
            }
            tools::MORE => self.select.click(one, true),
            tools::BOX | tools::BOX_MORE => {
                let proj = self.look.world();
                let mid = |id: &u32| w.get(*id).and_then(|e| proj.at(e.pos)).is_some_and(|a| self.look.framed(a));
                let all: Vec<Item> =
                    p.ids.iter().filter(|i| mid(i)).filter_map(|i| self.docs.item_of(*i, w)).filter(free).collect();
                self.select.add(all);
            }
            _ => {}
        }
    }
    pub fn queued(&mut self) -> Vec<crate::buttons::Target> {
        std::mem::take(&mut self.queue)
    }
}

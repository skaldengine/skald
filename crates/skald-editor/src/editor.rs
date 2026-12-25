//! Was alle Bereiche gemeinsam haben: geöffnete Dokumente, Auswahl, Ansicht, Einstellungen, Meldungen, Aufträge.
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

/// Die laufende Engine. Alles daran darf ein Bereich lesen und ändern, aber nur kurz: Es läuft in einem Bild.
pub struct Live<'a> {
    pub a: &'a mut Assets,
    pub r: Option<&'a mut Renderer>,
    pub gpu: Option<&'a Arc<Gpu>>,
    /// Beim Bearbeiten steht hier die Welt der Szene ohne Skript, beim Spielen das laufende Spiel
    pub game: &'a mut Game,
}

/// Bekommt jeder Bereich und jeder Befehl
pub struct Cx<'a> {
    pub ed: &'a mut Editor,
    /// `None`, solange das Spiel noch lädt
    pub live: Option<Live<'a>>,
}

/// Auftrag an das Programm, der erst nach der Oberfläche laufen kann
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// Diese Szene öffnen
    Scene(String),
    /// Welt aus den Dokumenten neu aufbauen
    Rebuild,
    /// Neue Modelle und Texturen der Szene nachladen
    Stock,
    /// Geänderte Materialien benutzen
    Materials,
    /// Geänderte Shader des Spiels benutzen, sie sind schon geprüft
    Shaders,
    /// Dieses Modell aus seinem geänderten Text nebenher neu aufbereiten
    Cook(String),
    Play(crate::play::Start),
    Pause(bool),
    /// So viele Bilder weiter, während angehalten ist
    Step(u32),
    /// Das laufende Spiel an diese Stelle seiner Aufzeichnung, Sekunden seit dem Start
    Rewind(f32),
    /// Die Aufzeichnung ab hier ansehen
    Again,
    Stop,
    /// Luau im laufenden Spiel ausführen
    Code(String),
    /// Klang abspielen
    Listen(String),
    /// Bereich in ein eigenes Fenster
    NewWindow(String),
    /// Dieses Projekt schließen und ein anderes öffnen, `None`: das Startfenster
    Project(Option<PathBuf>),
    Quit,
}

pub struct Editor {
    pub root: Workspace,
    pub game: String,
    pub docs: Docs,
    pub select: Selection,
    /// Offenes Teil des ausgewählten Prefabs
    pub parts: crate::inspector::parts::Parts,
    pub sync: Sync,
    /// Offene Szenen
    pub tabs: crate::tabs::Tabs,
    /// Bilder zu den Schritten im Verlauf
    pub album: crate::history::Album,
    /// Fremde Änderungen, die noch niemand durchgesehen hat
    pub review: crate::review::Pending,
    pub library: Library,
    pub preview: Preview,
    /// Warum die Szene gerade nicht zu dem passt, was im Text steht
    pub problem: Option<String>,
    /// Zuletzt Kopiertes, und was noch in die Zwischenablage des Systems soll
    pub clip: String,
    pub copied: Option<String>,
    /// In diesen Achsen stand es dort, wo es herkommt
    pub clip_at: crate::inside::Frame,
    /// Kopierte Werte eines Feldes oder Abschnitts, siehe `inspector::values`
    pub values: Vec<(String, skald_edit::Value)>,
    pub prompt: Option<Prompt>,
    pub import: crate::import::Import,
    pub question: Option<Question>,
    pub naming: crate::naming::Naming,
    /// Feld, dessen Änderung noch nicht abgeschlossen ist, siehe [`Self::step`]
    pub editing: Option<egui::Id>,
    pub prefs: Prefs,
    pub keys: Keys,
    pub log: Log,
    pub toasts: Toasts,
    /// Kamera und Anzeige des Bildbereichs
    pub look: Look,
    pub play: crate::play::Play,
    pub together: crate::together::Together,
    pub stats: Stats,
    /// Befehlssuche offen
    pub palette: Option<crate::shell::Palette>,
    /// Danach soll dieser Bereich suchen, siehe [`Self::find_in`]
    pub seek: Option<(&'static str, String)>,
    /// Bereich öffnen oder nach vorn holen
    pub show: crate::shell::Wishes,
    pub pictures: crate::pictures::Pictures,
    pub sequence: crate::sequence::Sequence,
    pub story: crate::story::Story,
    /// Offene Textdatei im Bereich „Files“
    pub data: crate::data::Data,
    /// Offenes Skript
    pub code: crate::code::Code,
    pub material: crate::material::Open,
    pub shaders: crate::shaders::Shaders,
    pub effects: crate::effects::Open,
    pub clips: crate::clips::Clips,
    /// Bilder und Bereiche für 2D
    pub flat: crate::flat2d::Flat,
    pub bots: crate::bots::Bots,
    pub sound: crate::sound::Sound,
    pub player: crate::player::Player,
    /// Offener Bewegungsgraph
    pub moves: crate::graph::sheet::Sheet,
    pub profile: crate::profile::Profile,
    /// Seite der Anleitung, die sich öffnen soll, siehe [`Self::explain`]
    pub manual: Option<String>,
    pub tour: Option<crate::tour::Tour>,
    /// Projekte anlegen, öffnen, wechseln
    pub projects: crate::projects::Menu,
    asks: Vec<Ask>,
    /// Befehle, die nach der Oberfläche laufen, siehe [`Self::run`]
    queue: Vec<crate::buttons::Target>,
}

/// Zahlen für die Statuszeile
#[derive(Clone, Default, Debug)]
pub struct Stats {
    pub fps: f32,
    pub gpu_ms: f32,
    pub cpu_ms: f32,
    pub ui_ms: f32,
    /// So lange wartet der Prozessor auf Karte und Bildschirm
    pub wait_ms: f32,
    /// Grafikspeicher in MB: benutzt, vorhanden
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
            material: Default::default(),
            shaders: Default::default(),
            effects: Default::default(),
            clips: Default::default(),
            flat: Default::default(),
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
            review: Default::default(),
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
    /// Eigener Ordner für dieses Spiel, nicht im Repository
    pub fn dir(&self) -> PathBuf {
        self.root.join("cache/editor").join(&self.game)
    }
    pub fn ask(&mut self, a: Ask) {
        if !self.asks.contains(&a) {
            self.asks.push(a);
        }
    }
    /// Bereich öffnen und sein Suchfeld füllen
    pub fn find_in(&mut self, panel: &'static str, text: &str) {
        self.seek = Some((panel, text.into()));
        self.show.push(panel.into());
    }
    /// Für den Bereich selbst: Soll er nach etwas suchen?
    pub fn sought(&mut self, panel: &str) -> Option<String> {
        self.seek.take_if(|s| s.0 == panel).map(|s| s.1)
    }
    pub fn asked(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }
    /// Befehl ausführen, sobald alle Bereiche gezeichnet sind
    pub fn run(&mut self, id: &str) {
        match crate::buttons::targets().find(|t| t.id() == id) {
            Some(t) => self.queue.push(t),
            None => log::warn!("The editor has no command '{id}'"),
        }
    }
    /// Umrisse, Raster und Frage für das nächste Bild
    pub fn edit_view(&mut self) -> EditView {
        let l = &mut self.look;
        let axis = l.side.map_or(1, |s| s.axis()) as u32;
        let cell = self.prefs.snap_move.max(0.1);
        let grid = l.show.grid.then_some(Grid { axis, at: 0.0, cell, strength: 0.75 });
        let pick = l.pick.take();
        let marks = if l.show.outline { self.marks() } else { HashMap::new() };
        EditView { marks, grid, pick }
    }
    fn marks(&self) -> HashMap<u32, u32> {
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
    /// Antwort des Renderers auf [`Look::pick`]
    pub fn picked(&mut self, p: Picked, w: &World) {
        let free = |i: &Item| !self.select.locked.contains(&i.thing);
        let one = p.id.and_then(|id| self.docs.item_of(id, w)).filter(free);
        match p.tag {
            tools::HOVER => self.select.hover = one,
            tools::CLICK => {
                self.part_clicked(one, p.id);
                self.select.click(one, false);
            }
            tools::MORE => self.select.click(one, true),
            tools::BOX | tools::BOX_MORE => {
                let proj = self.look.world();
                // Gelände und Wände gehen durch jeden Rahmen: Es zählt, wessen Mitte darin liegt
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

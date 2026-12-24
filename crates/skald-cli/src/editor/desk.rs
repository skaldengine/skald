//! Das Herz von `skald edit`: Oberfläche, Spiel und Dev-Modus in einem Bild. Weiß nichts von Fenstern.
use super::{Opts, rewind::Rewind, snap::Snap, sound::Sound, studio::Studio, together::Together};
use crate::{
    boot,
    dev::{By, Dev},
    engine::{Ahead, Engine, Loaded},
    session::Session,
};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_core::{input::Input, script::Game};
use skald_editor::{
    Ask, Editor, Live, Shell,
    egui::{PlatformOutput, RawInput},
    paint::{Canvas, Painter},
    toast::Tone,
    viewport::Cam,
};
use skald_gpu::{Gpu, LOAD, Swapchain};
use std::{
    path::PathBuf,
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// Größe, für die beim Laden Texturen gewählt werden
const SIZE: [u32; 2] = [1600, 900];
/// So lange werden vor dem ersten Bild noch Texturen verfeinert, der Rest kommt, während man schon arbeitet
const SHARPEN: Duration = Duration::from_millis(150);

pub struct Desk {
    pub shell: Shell,
    pub gpu: Arc<Gpu>,
    pub(super) painter: Painter,
    pub game: Option<Box<Session>>,
    job: Option<JoinHandle<Result<Loaded>>>,
    pub dev: Dev,
    /// Die bearbeitete Welt, solange gespielt wird
    pub(super) parked: Option<Game>,
    /// Mehrere spielen zusammen, dann liegt dort die bearbeitete Welt
    pub(super) together: Option<Together>,
    pub(super) steps: u32,
    pub(super) rewind: Rewind,
    pub(super) studio: Studio,
    pub(super) snap: Snap,
    pub(super) sound: Sound,
    root: Workspace,
    pub(super) mute: bool,
    /// Das Studio zeichnet gerade Vorschaubilder
    pub drawing: bool,
    /// Bilder, die noch gezeichnet werden, bis Licht und Kanten ruhig sind
    pub busy: u32,
    pub(super) seen: Option<(Cam, [u32; 2], u32, u32)>,
    pub quit: bool,
    /// Nach dem Beenden weiter mit diesem Projekt, `Some(None)`: mit dem Startfenster
    pub next: Option<Option<PathBuf>>,
    pub(super) frames: (u32, Instant),
    /// Ende des letzten gezeichneten Bildes
    pub(super) last: Instant,
}
/// Ein Bild eines Fensters
pub struct Done {
    pub platform: PlatformOutput,
    /// Fenster muss neu angelegt werden
    pub stale: bool,
    pub again: Duration,
}

impl Desk {
    pub fn new(gpu: Arc<Gpu>, root: &Workspace, game: &str, o: &Opts, fixed: bool) -> Result<Self> {
        let mut ed = Editor::new(root.clone(), game);
        let scene = o.scene.clone().map_or_else(|| last_scene(&ed, root, game), Ok)?;
        if fixed {
            ed.docs.apart();
            ed.tabs.apart = true;
        }
        ed.docs.open(&scene)?;
        // Erst danach: Die Sicherung eines Editors, der noch läuft, ist keine verlorene Arbeit
        let mut dev = Dev::start(root, game, By::Editor)?;
        if !fixed {
            ed.offer_lost();
        }
        (dev.light, dev.still) = (true, true);
        let mut d = Self {
            painter: Painter::new(&gpu, boot::shaders(root))?,
            shell: Shell::new(ed, fixed),
            game: None,
            job: None,
            dev,
            parked: None,
            together: None,
            steps: 0,
            rewind: Rewind::default(),
            studio: Studio::default(),
            snap: Snap::new(&gpu, !fixed),
            sound: Sound::default(),
            root: root.clone(),
            mute: o.mute || fixed,
            drawing: false,
            busy: 60,
            seen: None,
            quit: false,
            next: None,
            frames: (0, Instant::now()),
            last: Instant::now(),
            gpu,
        };
        d.load();
        Ok(d)
    }
    fn load(&mut self) {
        let ed = &self.shell.ed;
        let (gpu, root, game, scene) = (self.gpu.clone(), self.root.clone(), ed.game.clone(), ed.docs.scene.clone());
        // Wer im Editor probiert, spielt mit eigenen Spielständen. Ein Lauf aus einem Skript behält keine
        let saves = (!ed.tabs.apart).then(|| ed.dir().join("saves"));
        LOAD.begin(0, 1);
        // Ein Lauf aus einem Skript braucht jedes Mal dasselbe Bild, ein Mensch will anfangen
        let limit = if self.shell.fixed { Duration::MAX } else { SHARPEN };
        let work = move || {
            let ahead = Ahead::new(&root, &game, Some(&scene), None)?.lenient(true);
            let l = Engine::load(&gpu, &root, ahead, SIZE, limit)?;
            saves.iter().for_each(|d| l.open_saves(d));
            Ok(l)
        };
        let job = std::thread::Builder::new().name("laden".into()).stack_size(8 << 20).spawn(work);
        self.job = Some(job.expect("Thread"));
    }
    /// Einmal je Runde: Geladenes übernehmen, Dateien und Befehle abarbeiten. `wait`: auf das Laden warten
    pub fn pump(&mut self, wait: bool) -> Result<()> {
        if let Some(j) = self.job.take_if(|j| wait || j.is_finished()) {
            let l = j.join().unwrap_or_else(|_| anyhow::bail!("Loading crashed"));
            match l.and_then(|l| Engine::still(self.gpu.clone(), l, SIZE)) {
                Ok(e) => self.begin(e),
                Err(e) if wait => return Err(e),
                Err(e) => {
                    log::error!("{e:#}");
                    self.shell.ed.play.error = Some(format!("{e:#}"));
                }
            }
        }
        let Some(s) = &mut self.game else {
            // Der Ladefehler ist vermutlich behoben
            if self.job.is_none() && self.dev.touched() {
                self.shell.ed.play.error = None;
                self.load();
            }
            return Ok(());
        };
        self.quit |= self.dev.pump(s)?;
        // Beim Spielen meldet es play.rs
        if !self.shell.ed.play.on()
            && let Some(b) = s.banner.take()
        {
            self.shell.ed.toasts.add(Tone::Bad, b);
        }
        if !self.dev.changed.is_empty() {
            self.changed();
        }
        let Some(s) = &mut self.game else { return Ok(()) };
        if self.shell.ed.play.on() {
            self.sound = Sound::default();
        } else {
            self.sound.pump(s);
            // Ohne Fenster stört es niemanden
            let most = Duration::from_millis(if self.shell.fixed { 60 } else { 5 });
            self.drawing = self.studio.step(&self.gpu, &self.root, &s.e.a, &mut self.shell.ed, most);
        }
        Ok(())
    }
    /// Dateien sind anders. Was in `own` steht, führt der Editor selbst nach, auch Bilder in 2D, deren Text bei ihm offen
    /// ist. Für alles andere entsteht die Welt neu
    fn changed(&mut self) {
        let files = std::mem::take(&mut self.dev.changed);
        self.shell.ed.disk_changed();
        let inside = |p: &PathBuf, d: &str| self.dev.within(p).is_some_and(|r| r.starts_with(d));
        let own = |p: &PathBuf| {
            ["scenes", "prefabs", "materials", "materials.toml", "cutscenes", "lands", "tracks", "effects"]
                .into_iter()
                .any(|d| inside(p, d))
        };
        if let Some(s) = self.game.as_ref().filter(|_| files.iter().any(|p| inside(p, "effects")))
            && let Err(e) = s.e.game.world.borrow_mut().know_effects(&s.e.a)
        {
            log::error!("{e:#}");
        }
        let (docs, play) = (&self.shell.ed.docs.p, self.shell.ed.play.on());
        let picture = |p: &PathBuf| {
            let rel = p.strip_prefix(docs.game()).ok().map(|r| r.to_string_lossy().replace('\\', "/"));
            rel.is_some_and(|r| {
                (r.starts_with("sprites/") || !play && r.starts_with("tiles/")) && docs.root(&r).is_some()
            })
        };
        if self.dev.still && !files.iter().all(|p| own(p) || picture(p)) {
            self.rebuild();
        }
        self.busy = 60;
    }
    fn begin(&mut self, mut e: Engine) {
        e.gently();
        let ed = &mut self.shell.ed;
        ed.docs.p.publish(&e.a);
        ed.enter_world(&e.game.world.borrow());
        ed.catch_up();
        ed.look.enter(&ed.docs.scene, &e.game.world.borrow());
        let mut s = Session::new(e);
        (s.auto_scale, s.paused) = (false, true);
        s.e.r.quality.scale = 0.75;
        self.game = Some(Box::new(s));
        self.busy = 90;
    }

    /// Ein Fenster rechnen und zeichnen. `keys`: Eingabe für das Spiel
    pub fn frame(
        &mut self,
        win: usize,
        raw: RawInput,
        size: [u32; 2],
        canvas: &mut Canvas,
        swap: Option<&Swapchain>,
        keys: Input,
    ) -> Result<Done> {
        let t = Instant::now();
        if win == 0 {
            self.shell.ed.library.thumbs.forget_seen();
            self.shell.ed.profile.rest();
        }
        let shown = self.shell.frame(win, raw, size, self.game.as_mut().map(|s| live(s)));
        if let Some(s) = &mut self.game
            && self.shell.ed.sync(&mut live(s))
        {
            self.busy = self.busy.max(40);
        }
        self.shell.ed.back_up();
        self.shell.ed.stats.ui_ms = t.elapsed().as_secs_f32() * 1000.0;
        for a in self.shell.ed.asked() {
            self.answer(a);
        }
        let stale = if win == 0 {
            self.draw(&shown.drawing, canvas, swap, keys)?
        } else {
            self.only_ui(&shown.drawing, canvas, swap)?
        };
        Ok(Done { platform: shown.platform, stale, again: shown.again })
    }
    fn answer(&mut self, a: Ask) {
        self.busy = 60;
        match a {
            Ask::Quit => self.quit = true,
            Ask::Project(p) => (self.next, self.quit) = (Some(p), true),
            Ask::NewWindow(id) => self.shell.detach(&id),
            Ask::Scene(s) => self.open(&s),
            Ask::Rebuild => self.rebuild(),
            Ask::Stock => self.supply(|e| e.restock()),
            Ask::Materials => {
                let mut now = None;
                self.supply(|e| {
                    let m = e.a.materials()?;
                    e.use_materials(&m)?;
                    now = Some(m);
                    Ok(())
                });
                // Der Dev-Modus setzt seinen Stand ein, wenn eine Textur neu ist: Es muss derselbe sein
                self.dev.mats = now.unwrap_or(std::mem::take(&mut self.dev.mats));
            }
            Ask::Cook(m) => {
                let s = self.game.as_ref();
                if s.is_some_and(|s| !self.dev.cook(s, &m)) {
                    self.shell.ed.ask(Ask::Cook(m));
                }
            }
            Ask::Play(s) => self.play(s),
            Ask::Pause(p) => self.pause(p),
            Ask::Step(n) => self.steps += n,
            Ask::Rewind(t) => self.rewind(t),
            Ask::Again => {
                self.pause(false);
                self.shell.ed.play.again = self.shell.ed.play.on();
            }
            Ask::Stop => self.stop(),
            Ask::Code(c) => self.code(&c),
            Ask::Listen(n) => {
                if let Some(s) = &mut self.game {
                    self.sound.play(s, &n, self.mute, &mut self.shell.ed);
                }
            }
        }
    }
}

pub(super) fn live(s: &mut Session) -> Live<'_> {
    Live { a: &mut s.e.a, r: &mut s.e.r, gpu: &s.e.gpu, game: &mut s.e.game }
}
/// Zuletzt geöffnete Szene, sonst die erste des Spiels
fn last_scene(ed: &Editor, root: &Workspace, game: &str) -> Result<String> {
    let a = skald_core::assets::Assets::open(root, game)?;
    let last = std::fs::read_to_string(ed.dir().join("scene.txt")).unwrap_or_default();
    let known = a.list("scenes", "toml").contains(&last);
    Ok(if known { last } else { a.folder.info.start })
}

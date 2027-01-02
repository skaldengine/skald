use super::{
    Opts, glance::Glances, quality::SCALE, rewind::Rewind, snap::Snap, sound::Sound, studio::Studio,
    together::Together, views::Views,
};
use crate::{
    boot,
    dev::{By, Dev},
    engine::{Ahead, Engine, Img, Loaded},
    session::Session,
};
use anyhow::Result;
use serde_json::{Value, json};
use skald_core::files::Workspace;
use skald_core::{
    input::Input,
    script::{Game, debug::Go},
    tick::Stage,
};
use skald_editor::{
    Ask, Editor, Live, Shell,
    egui::{PlatformOutput, RawInput},
    paint::{Canvas, Painter},
    toast::Tone,
};
use skald_gpu::{Gpu, LOAD, Swapchain};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

const SIZE: [u32; 2] = [1600, 900];
const SHARPEN: Duration = Duration::from_millis(150);
const LATE: Duration = Duration::from_secs(3);

pub struct Desk {
    pub shell: Shell,
    pub gpu: Arc<Gpu>,
    pub(super) painter: Painter,
    pub game: Option<Box<Session>>,
    job: Option<JoinHandle<Result<Loaded>>>,
    pub dev: Dev,
    pub(super) parked: Option<Game>,
    pub(super) together: Option<Together>,
    pub(super) missed: bool,
    pub(super) quality: Option<&'static str>,
    pub(super) steps: u32,
    pub(super) rewind: Rewind,
    pub(super) studio: Studio,
    pub(super) snap: Snap,
    pub(super) sound: Sound,
    pub(super) glances: Glances,
    pub(super) stage: Stage,
    pub(super) root: Workspace,
    pub(super) mute: bool,
    pub drawing: bool,
    pub views: Views,
    pub fresh: bool,
    pub quit: bool,
    pub next: Option<Option<PathBuf>>,
    pub(super) frames: (u32, Instant),
    pub(super) last: Instant,
}
pub struct Done {
    pub platform: PlatformOutput,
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
        let mut dev = Dev::start(root, game, By::Editor)?;
        if !fixed {
            ed.offer_lost();
            ed.recall_breakpoints();
        }
        (dev.light, dev.still) = (true, true);
        if gpu.is_paper() {
            dev.hold_materials(LATE);
        }
        let mut d = Self {
            painter: Painter::new(&gpu, boot::shaders_on(&gpu, root))?,
            shell: Shell::new(ed, fixed),
            game: None,
            job: None,
            dev,
            parked: None,
            together: None,
            missed: false,
            quality: None,
            steps: 0,
            rewind: Rewind::default(),
            studio: Studio::default(),
            snap: Snap::new(&gpu, !fixed),
            sound: Sound::default(),
            glances: Glances::default(),
            stage: Stage::default(),
            root: root.clone(),
            mute: o.mute || fixed,
            drawing: false,
            views: Views::default(),
            fresh: false,
            quit: false,
            next: None,
            frames: (0, Instant::now()),
            last: Instant::now(),
            gpu,
        };
        d.shell.wins[0].bar.own = o.bar;
        d.load();
        Ok(d)
    }
    fn load(&mut self) {
        let ed = &self.shell.ed;
        let (gpu, root, game, scene) = (self.gpu.clone(), self.root.clone(), ed.game.clone(), ed.docs.scene.clone());
        let saves = (!ed.tabs.apart).then(|| ed.dir().join("saves"));
        LOAD.begin(0, 1);
        let limit = if self.shell.fixed { Duration::MAX } else { SHARPEN };
        let work = move || {
            let ahead = Ahead::new(&root, &game, Some(&scene), None)?.lenient(true);
            let l = Engine::load(&gpu, &root, ahead, SIZE, limit)?;
            saves.iter().for_each(|d| l.open_saves(d));
            Ok(l)
        };
        let job = std::thread::Builder::new().name("loading".into()).stack_size(8 << 20).spawn(work);
        self.job = Some(job.expect("Thread"));
    }
    pub fn reads(&self) -> bool {
        !self.dev.is_settled()
    }
    pub fn waits(&self) -> bool {
        let loads = self.job.is_some() || self.dev.waits() || self.snap.waits() || self.glances.waits();
        loads || self.drawing || self.shell.ed.waits()
    }
    pub fn pump(&mut self, wait: bool) -> Result<()> {
        self.shell.ed.back_up();
        self.shell.ed.heed_own_work();
        self.obey();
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
        self.draw_as_chosen();
        let Some(s) = &mut self.game else {
            if self.job.is_none() && self.dev.touched() {
                self.shell.ed.play.error = None;
                self.load();
            }
            return Ok(());
        };
        self.quit |= self.dev.pump(s)?;
        if std::mem::take(&mut self.dev.heard) {
            self.views.stir(40);
        }
        if self.snap.waits() {
            self.snap.step(&mut self.shell.ed, None, false)?;
        }
        if !self.shell.ed.play.on()
            && let Some(b) = s.banner.take()
        {
            self.shell.ed.toasts.add(Tone::Bad, b);
        }
        if !self.dev.changed.is_empty() || self.dev.remade {
            self.changed();
        }
        let Some(s) = &mut self.game else { return Ok(()) };
        if self.shell.ed.play.on() {
            self.sound = Sound::default();
        } else {
            self.sound.pump(s);
            let most = Duration::from_millis(if self.shell.fixed { 60 } else { 5 });
            self.drawing = self.studio.step(&self.gpu, &self.root, &s.e.a, &mut self.shell.ed, most);
        }
        Ok(())
    }
    fn begin(&mut self, mut e: Engine) {
        e.gently();
        let ed = &mut self.shell.ed;
        ed.docs.p.publish(&e.a);
        ed.enter_world(&e.game.world.borrow());
        ed.catch_up();
        ed.look.enter(&ed.docs.scene, &e.game.world.borrow());
        let mut s = Session::new(e);
        (s.auto_scale, s.paused, s.unsigned) = (false, true, true);
        s.e.r.quality.scale = SCALE;
        self.game = Some(Box::new(s));
        self.views.stir(90);
    }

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
            self.shell.reads = self.glances.reads();
        }
        let shown = self.shell.frame(win, raw, size, self.game.as_mut().map(|s| live(s)));
        if let Some(s) = &mut self.game
            && self.shell.ed.sync(&mut live(s))
        {
            self.views.stir(40);
        }
        self.shell.ed.stats.ui_ms = t.elapsed().as_secs_f32() * 1000.0;
        for a in self.shell.ed.asked() {
            self.answer(a);
        }
        let stale = if win == 0 {
            self.draw(&shown.drawing, canvas, swap, keys)?
        } else {
            self.only_ui(&shown.drawing, canvas, swap)?
        };
        if win == 0 && self.glances.waits() {
            let (calm, to) = (self.views.left() <= 2 && self.job.is_none(), self.dev.dir.join("editor.png"));
            self.glances.seen(&mut self.shell, calm, || picture(canvas, &to));
        }
        Ok(Done { platform: shown.platform, stale, again: shown.again })
    }
    fn is_early(&self) -> bool {
        self.job.is_some() || self.game.is_some() && !self.dev.is_settled()
    }
    fn answer(&mut self, a: Ask) {
        self.views.stir(60);
        match a {
            Ask::Quit => self.quit = true,
            Ask::Project(p) => (self.next, self.quit) = (Some(p), true),
            Ask::NewWindow(id) => self.shell.detach(&id),
            Ask::Scene(s) => self.open(&s),
            Ask::Rebuild => self.rebuild(),
            Ask::Stock => self.supply(|e| e.restock()),
            Ask::Materials => self.renew_materials(),
            Ask::Shaders => self.renew_shaders(),
            Ask::Cook(m) => {
                let s = self.game.as_ref();
                if s.is_some_and(|s| !self.dev.cook(s, &m)) {
                    self.shell.ed.ask(Ask::Cook(m));
                }
            }
            Ask::Play(s) if self.is_early() => self.shell.ed.ask(Ask::Play(s)),
            Ask::Play(s) => self.play(s),
            Ask::Pause(p) => self.pause(p),
            Ask::Step(_) if self.is_stopped() => {
                self.shell.ed.debug.let_go();
                self.go(Go::On);
            }
            Ask::Step(n) => self.steps += n,
            Ask::Go(go) => self.go(go),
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

fn picture(canvas: &Canvas, to: &Path) -> Result<Value> {
    let (w, h, px) = canvas.capture()?;
    Img { w, h, px }.save(to)?;
    Ok(json!({"images": [to], "size": [w, h]}))
}
pub(super) fn live(s: &mut Session) -> Live<'_> {
    Live { a: &mut s.e.a, r: Some(&mut *s.e.r), gpu: Some(&s.e.gpu), game: &mut s.e.game }
}
pub(super) fn last_scene(ed: &Editor, root: &Workspace, game: &str) -> Result<String> {
    let a = skald_core::assets::Assets::open(root, game)?;
    let last = std::fs::read_to_string(ed.dir().join("scene.txt")).unwrap_or_default();
    let known = a.list("scenes", "toml").contains(&last) || a.packs.is_example(&last);
    Ok(if known { last } else { a.folder.info.start })
}

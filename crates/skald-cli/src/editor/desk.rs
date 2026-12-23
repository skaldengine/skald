//! Das Herz von `skald edit`: Oberfläche, Spiel und Dev-Modus in einem Bild. Weiß nichts von Fenstern.
use super::{Opts, sound::Sound, studio::Studio};
use crate::{
    boot,
    dev::Dev,
    engine::{Engine, Eye, Loaded},
    session::Session,
};
use anyhow::Result;
use skald_core::{input::Input, script::Game};
use skald_editor::{
    Ask, Editor, Live, Shell,
    egui::{PlatformOutput, RawInput},
    paint::{Canvas, Drawing, Painter, Top},
    viewport::Cam,
};
use skald_gpu::{Gpu, LOAD, ShaderPaths, Swapchain};
use skald_render::show;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// Größe, für die beim Laden Texturen gewählt werden
const SIZE: [u32; 2] = [1600, 900];

pub struct Desk {
    pub shell: Shell,
    pub gpu: Arc<Gpu>,
    painter: Painter,
    pub game: Option<Box<Session>>,
    job: Option<JoinHandle<Result<Loaded>>>,
    pub dev: Dev,
    /// Die bearbeitete Welt, solange gespielt wird
    pub(super) parked: Option<Game>,
    pub(super) steps: u32,
    studio: Studio,
    pub(super) sound: Sound,
    root: PathBuf,
    pub(super) mute: bool,
    /// Das Studio zeichnet gerade Vorschaubilder
    pub drawing: bool,
    /// Bilder, die noch gezeichnet werden, bis Licht und Kanten ruhig sind
    pub busy: u32,
    seen: Option<(Cam, [u32; 2], u32)>,
    pub quit: bool,
    frames: (u32, Instant),
}
/// Ein Bild eines Fensters
pub struct Done {
    pub platform: PlatformOutput,
    /// Fenster muss neu angelegt werden
    pub stale: bool,
    pub again: Duration,
}

impl Desk {
    pub fn new(gpu: Arc<Gpu>, root: &Path, game: &str, o: &Opts, fixed: bool) -> Result<Self> {
        let spirv = root.join("cache/shaders");
        let driver = spirv.join("pipelines.bin");
        let paths = ShaderPaths { src: root.join("shaders"), driver, spirv, slangc: boot::slangc(root) };
        let mut ed = Editor::new(root.into(), game);
        let scene = o.scene.clone().map_or_else(|| last_scene(&ed, root, game), Ok)?;
        if fixed {
            ed.docs.apart();
        }
        ed.docs.open(&scene)?;
        if !fixed {
            ed.offer_lost();
        }
        let mut dev = Dev::start(root, game)?;
        (dev.light, dev.still) = (true, true);
        let mut d = Self {
            painter: Painter::new(&gpu, paths)?,
            shell: Shell::new(ed, fixed),
            game: None,
            job: None,
            dev,
            parked: None,
            steps: 0,
            studio: Studio::default(),
            sound: Sound::default(),
            root: root.into(),
            mute: o.mute || fixed,
            drawing: false,
            busy: 60,
            seen: None,
            quit: false,
            frames: (0, Instant::now()),
            gpu,
        };
        d.load();
        Ok(d)
    }
    fn load(&mut self) {
        let ed = &self.shell.ed;
        let (gpu, root, game, scene) = (self.gpu.clone(), self.root.clone(), ed.game.clone(), ed.docs.scene.clone());
        LOAD.begin(0, 1);
        let work = move || Engine::load(&gpu, &root, &game, Some(&scene), SIZE);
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
        if !self.dev.changed.is_empty() {
            let files = std::mem::take(&mut self.dev.changed);
            self.shell.ed.disk_changed();
            // Szenen, Prefabs und Materialien führt der Editor selbst nach
            let own = |p: &PathBuf| ["scenes", "prefabs", "materials"].iter().any(|d| p.components().any(|c| c.as_os_str() == *d));
            if !files.iter().all(|p| own(p) || p.ends_with("materials.toml")) && self.dev.still {
                self.rebuild();
            }
            self.busy = 60;
        }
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
    fn begin(&mut self, mut e: Engine) {
        e.gently();
        let c = e.game.world.borrow().cam;
        let ed = &mut self.shell.ed;
        ed.docs.p.publish(&e.a);
        ed.enter_world(&e.game.world.borrow());
        ed.look.enter(&ed.docs.scene, Cam::looking(c.pos, c.target, c.fov.max(40.0)));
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
        let shown = self.shell.frame(win, raw, size, self.game.as_mut().map(|s| live(s)));
        if let Some(s) = &mut self.game
            && self.shell.ed.sync(&mut live(s))
        {
            self.busy = self.busy.max(40);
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
        Ok(Done { platform: shown.platform, stale, again: shown.again })
    }
    fn answer(&mut self, a: Ask) {
        self.busy = 60;
        match a {
            Ask::Quit => self.quit = true,
            Ask::NewWindow(id) => self.shell.detach(&id),
            Ask::Scene(s) => self.open(&s),
            Ask::Rebuild => self.rebuild(),
            Ask::Stock => self.supply(|e| e.restock()),
            Ask::Materials => self.supply(|e| {
                let m = e.a.materials()?;
                e.use_materials(&m)
            }),
            Ask::Play(s) => self.play(s),
            Ask::Pause(p) => self.pause(p),
            Ask::Step(n) => self.steps += n,
            Ask::Stop => self.stop(),
            Ask::Listen(n) => {
                if let Some(s) = &mut self.game {
                    self.sound.play(s, &n, self.mute, &mut self.shell.ed);
                }
            }
        }
    }
    /// Muss das Spiel in diesem Bild neu gezeichnet werden?
    fn moves(&mut self) -> bool {
        let l = &self.shell.ed.look;
        let now = Some((l.view(), l.size, l.debug));
        if self.seen != now || l.pick.is_some() {
            self.busy = self.busy.max(40);
            self.seen = now;
        }
        let picking = self.game.as_ref().is_some_and(|s| s.e.r.picking());
        let run = self.busy > 0 || picking || self.shell.ed.prefs.realtime || self.shell.ed.play.on();
        self.busy = self.busy.saturating_sub(1);
        run
    }
    fn draw(&mut self, d: &Drawing, canvas: &mut Canvas, swap: Option<&Swapchain>, keys: Input) -> Result<bool> {
        let ready = self.game.is_some() && self.shell.ed.look.size != [0; 2];
        if !ready || !self.moves() {
            return self.only_ui(d, canvas, swap);
        }
        let ed = &mut self.shell.ed;
        let s = self.game.as_mut().unwrap();
        s.e.size = ed.look.size;
        let playing = ed.play.on();
        let edit = if playing { None } else { Some(ed.edit_view()) };
        let clear_air = ed.look.side.is_some() && !playing;
        let preview = self.studio.picture();
        let mut top = Top { painter: &self.painter, canvas, drawing: d, preview, edit, clear_air };
        let t = Instant::now();
        let stale = if playing {
            super::play::frame(s, ed, keys, &mut self.steps, swap, &mut top)?
        } else {
            if !s.e.arrive(Duration::from_millis(8))? {
                self.busy = self.busy.max(40);
            }
            let c = ed.look.view();
            {
                let mut w = s.e.game.world.borrow_mut();
                w.breathe(if ed.prefs.realtime { keys.dt } else { 0.0 });
                // Was mit der Entfernung verschwindet, richtet sich nach dem Drehpunkt, nicht nach dem fernen Auge
                (w.cam.pos, w.cam.target) = (ed.look.cam.pos, ed.look.cam.pivot());
            }
            let target = Some(c.pos + c.forward() * c.dist);
            let eye = Eye { pos: Some(c.pos), target, fov: Some(c.fov), debug: ed.look.debug };
            s.e.draw_with(swap, &eye, Some(&mut top))?
        };
        if let Some(p) = s.e.r.picked() {
            ed.picked(p, &s.e.game.world.borrow());
        }
        ed.stats.cpu_ms = t.elapsed().as_secs_f32() * 1000.0;
        self.measure();
        Ok(stale)
    }
    /// Nur die Oberfläche neu, das Bild des Spiels steht
    fn only_ui(&mut self, d: &Drawing, canvas: &mut Canvas, swap: Option<&Swapchain>) -> Result<bool> {
        let cmd = self.gpu.begin()?;
        let image = match swap {
            Some(s) => match s.acquire(&cmd)? {
                Some(i) => Some((s, i)),
                None => {
                    self.gpu.submit(cmd, None)?;
                    return Ok(true);
                }
            },
            None => None,
        };
        let pictures = [self.game.as_ref().and_then(|s| s.e.r.picture()), self.studio.picture()];
        self.painter.draw(&cmd, canvas, d, pictures)?;
        if let Some((s, i)) = image {
            show(&cmd, canvas.image()?, &s.images[i as usize]);
        }
        self.gpu.submit(cmd, image)
    }
    fn measure(&mut self) {
        let Some(s) = &self.game else { return };
        self.frames.0 += 1;
        let t = self.frames.1.elapsed().as_secs_f32();
        if t < 0.5 {
            return;
        }
        let st = &mut self.shell.ed.stats;
        st.fps = self.frames.0 as f32 / t;
        self.frames = (0, Instant::now());
        // Zeiten des Studios gehören nicht hierher
        if !self.drawing {
            (st.gpu_ms, st.scopes) = (s.e.gpu_ms(), s.e.timings());
        }
        let (used, all) = self.gpu.memory();
        st.memory = [used >> 20, all >> 20];
    }
}

fn live(s: &mut Session) -> Live<'_> {
    Live { a: &mut s.e.a, r: &mut s.e.r, gpu: &s.e.gpu, game: &mut s.e.game }
}
/// Zuletzt geöffnete Szene, sonst die erste des Spiels
fn last_scene(ed: &Editor, root: &Path, game: &str) -> Result<String> {
    let a = skald_core::assets::Assets::open(root, game)?;
    let last = std::fs::read_to_string(ed.dir().join("scene.txt")).unwrap_or_default();
    let known = a.list("scenes", "toml").contains(&last);
    Ok(if known { last } else { a.info.start })
}

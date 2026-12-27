use super::super::{
    acts::obey,
    desk::last_scene,
    glance::Glances,
    halt::{Halt, follow, leave},
    play::{begun, opened, paused, playing, pose, stopped},
    views::Views,
};
use super::seat::Seat;
use crate::dev::{By, Dev};
use anyhow::{Result, anyhow, bail};
use skald_core::{
    assets::Assets,
    files::Workspace,
    input::Input,
    script::{Game, debug::Go},
    tick::Stage,
};
use skald_editor::{
    Ask, Cx, Editor, Live, Shell,
    egui::RawInput,
    play::{Mode, Start},
    viewport::aim,
};
use std::{
    mem::{replace, take},
    path::PathBuf,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(3);
const MODEL: Duration = Duration::from_secs(10);
const NO_PICTURE: &str = "this editor runs with --no-gpu, so there is no picture of it. In words: skald editor windows";

pub struct Table {
    pub shell: Shell,
    a: Assets,
    pub game: Game,
    parked: Option<Game>,
    pub(super) halt: Halt,
    missed: bool,
    steps: u32,
    stage: Stage,
    pub views: Views,
    pub next: Option<Option<PathBuf>>,
    pub(super) dev: Option<Dev>,
    pub(super) seat: Seat,
    glances: Glances,
}
fn live<'a>(a: &'a mut Assets, game: &'a mut Game) -> Live<'a> {
    Live { a, r: None, gpu: None, game }
}
fn still(a: &mut Assets, scene: &str) -> Result<Game> {
    know(a, scene)?;
    let w = Game::world(a, scene)?;
    Game::still(a, w)
}
fn know(a: &mut Assets, scene: &str) -> Result<()> {
    let need = a.needs(Some(scene))?;
    a.recut();
    a.load_infos(&need.models)
}

impl Table {
    pub fn new(root: &Workspace, game: &str, scene: Option<&str>) -> Result<Self> {
        let mut ed = Editor::new(root.clone(), game);
        let scene = scene.map_or_else(|| last_scene(&ed, root, game), |s| Ok(s.into()))?;
        ed.docs.apart();
        ed.tabs.apart = true;
        ed.docs.open(&scene)?;
        let mut a = Assets::open(root, game)?;
        let models = a.models_for(&scene)?;
        a.ready(&models)?;
        a.load_infos(&models)?;
        let world = still(&mut a, &scene)?;
        ed.docs.p.publish(&a);
        ed.enter_world(&world.world.borrow());
        ed.catch_up();
        ed.look.enter(&scene, &world.world.borrow());
        let dev = Dev::start(root, game, By::Editor);
        let dev = dev.inspect_err(|e| log::info!("Commands do not reach this editor: {e:#}")).ok();
        Ok(Self {
            shell: Shell::new(ed, true),
            a,
            game: world,
            parked: None,
            halt: Halt::default(),
            missed: false,
            steps: 0,
            stage: Stage::default(),
            views: Views::default(),
            next: None,
            dev,
            seat: Seat::default(),
            glances: Glances::default(),
        })
    }
    pub fn frame(&mut self, raw: RawInput, size: [u32; 2], keys: Input) -> (Duration, bool) {
        self.obey();
        self.shell.ed.library.thumbs.forget_seen();
        self.shell.ed.profile.rest();
        let shown = self.shell.frame(0, raw, size, Some(live(&mut self.a, &mut self.game)));
        self.glances.seen(&mut self.shell, true, || bail!(NO_PICTURE));
        if self.follow() {
            self.views.stir(40);
        }
        self.shell.ed.back_up();
        let turn = self.views.turn(&self.shell.ed, false, false);
        let drawn = turn.scene || turn.game;
        if self.shell.ed.play.on() {
            if turn.goes {
                self.tick(keys);
            }
            self.pick();
        } else if drawn {
            self.look(keys.dt);
        }
        (shown.again, drawn)
    }
    fn obey(&mut self) {
        let Some(dev) = &mut self.dev else { return };
        self.views.stir(obey(dev, &mut self.shell.ed, Some(&*self.game.world), &mut self.glances));
        self.live();
    }
    fn follow(&mut self) -> bool {
        let changed = self.shell.ed.sync(&mut live(&mut self.a, &mut self.game));
        self.shell.ed.asked().into_iter().for_each(|a| self.answer(a));
        changed
    }
    pub fn catch_up(&mut self) {
        self.keep_up();
        if self.shell.ed.sync.fetches() && !self.shell.ed.docs.p.is_open() {
            self.shell.ed.sync.await_model(Instant::now() + MODEL);
            self.keep_up();
        }
    }
    fn keep_up(&mut self) {
        let end = Instant::now() + PATIENCE;
        while !self.shell.ed.docs.p.is_open() && self.follow() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    fn look(&mut self, dt: f32) {
        let ed = &mut self.shell.ed;
        pose(ed, &mut self.stage, &mut self.game.world.borrow_mut(), dt);
        self.pick();
        self.stage.strike(&mut self.game.world.borrow_mut());
    }
    fn pick(&mut self) {
        let ed = &mut self.shell.ed;
        if let Some(p) = ed.look.pick.take() {
            let p = aim(&Cx { ed, live: Some(live(&mut self.a, &mut self.game)) }, p);
            self.shell.ed.picked(p, &self.game.world.borrow());
        }
    }
    fn tick(&mut self, keys: Input) {
        let step = self.steps > 0;
        self.steps = self.steps.saturating_sub(1);
        let p = &mut self.shell.ed.play;
        if p.error.is_some() || p.mode == Mode::Paused && !step {
            return;
        }
        let size = if p.screen.size == [0; 2] { self.shell.ed.look.size } else { p.screen.size };
        let r = self.halt.tick(&mut self.game, &self.a, keys, size);
        self.ticked(r);
    }
    fn go(&mut self, go: Go) {
        if self.halt.is_on() {
            let r = self.halt.go(&mut self.game, go);
            self.ticked(r);
        }
    }
    fn ticked(&mut self, r: Result<()>) {
        follow(&mut self.shell.ed);
        leave(&mut self.shell.ed, &self.game.world.borrow());
        let p = &mut self.shell.ed.play;
        if let Err(e) = r {
            log::error!("{e:#}");
            (p.captured, p.error) = (false, Some(format!("{e:#}")));
        }
        let mut w = self.game.world.borrow_mut();
        w.audio.clear();
        p.time = w.time as f32;
    }
    fn answer(&mut self, a: Ask) {
        self.views.stir(60);
        match a {
            Ask::Quit => {}
            Ask::Project(p) => self.next = Some(p),
            Ask::NewWindow(id) => self.shell.detach(&id),
            Ask::Scene(s) => self.open(&s),
            Ask::Rebuild => self.rebuild(),
            Ask::Play(from) => self.play(from),
            Ask::Pause(false) if self.halt.is_on() => self.go(Go::On),
            Ask::Pause(on) => paused(&mut self.shell.ed, on),
            Ask::Step(_) if self.halt.is_on() => {
                self.shell.ed.debug.let_go();
                self.go(Go::On);
            }
            Ask::Step(n) => self.steps += n,
            Ask::Go(go) => self.go(go),
            Ask::Stop => self.stop(),
            Ask::Code(c) => {
                if self.shell.ed.play.on() {
                    self.a.unsaved.replace(self.shell.ed.docs.p.unsaved());
                    let r = self.game.eval(&c).map(drop);
                    self.tell(r);
                }
            }
            Ask::Rewind(_) | Ask::Again => {
                self.tell(Err(anyhow!("Going back in time needs a graphics card")));
            }
            Ask::Stock | Ask::Materials | Ask::Shaders | Ask::Cook(_) | Ask::Listen(_) => {}
        }
    }
    fn tell(&mut self, r: Result<()>) -> bool {
        if let Err(e) = &r {
            self.shell.ed.failed(format!("{e:#}"));
        }
        r.is_ok()
    }
    fn renew(&mut self, scene: &str) -> Result<()> {
        self.shell.ed.docs.p.publish(&self.a);
        self.game = still(&mut self.a, scene)?;
        Ok(())
    }
    fn open(&mut self, scene: &str) {
        self.missed = false;
        self.stop();
        let old = self.shell.ed.docs.scene.clone();
        let r = self.shell.ed.docs.open(scene).and_then(|_| self.renew(scene));
        if self.tell(r) {
            opened(&mut self.shell.ed, &self.game.world.borrow());
        } else if self.shell.ed.docs.scene != old {
            let r = self.shell.ed.docs.open(&old);
            self.tell(r);
        }
    }
    pub(super) fn rebuild(&mut self) {
        self.missed = self.shell.ed.play.on();
        if self.missed {
            return;
        }
        let r = self.renew(&self.shell.ed.docs.scene.clone());
        if self.tell(r) {
            self.shell.ed.enter_world(&self.game.world.borrow());
            self.shell.ed.problem = None;
        }
    }
    fn play(&mut self, from: Start) {
        if self.parked.is_some() {
            return;
        }
        let ed = &mut self.shell.ed;
        ed.docs.p.publish(&self.a);
        ed.before_play(&self.game.world.borrow());
        let own = self.a.desk.settings.again(&self.a).map(|n| self.a.desk.settings = n);
        ed.arm();
        let new = own.and_then(|_| know(&mut self.a, &ed.docs.scene)).and_then(|_| begun(ed, &self.a, from));
        let r = new.map(|g| self.parked = Some(replace(&mut self.game, g)));
        if self.tell(r) {
            playing(&mut self.shell.ed, &self.game.world.borrow(), from);
        } else {
            self.shell.ed.disarm();
        }
    }
    fn stop(&mut self) {
        let Some(old) = self.parked.take() else { return };
        self.halt.finish(&mut self.game);
        self.game = old;
        self.shell.ed.disarm();
        self.steps = 0;
        stopped(&mut self.shell.ed, &self.game.world.borrow());
        if take(&mut self.missed) {
            self.rebuild();
        }
    }
}

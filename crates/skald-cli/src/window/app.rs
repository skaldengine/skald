mod rest;

use super::{
    Opts,
    bench::Bench,
    display::Display,
    loading::{Loading, begin},
    pace::Pace,
    page::Page,
};
use crate::{boot, crash::Trail, engine::Ahead, hitch::Recorder, keys::Keys, session::Session};
use anyhow::Result;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use skald_core::{
    assets::Assets,
    settings::{Desk, Pick},
};
use skald_gpu::{Gpu, Swapchain, Sync};
use std::{
    sync::{Arc, atomic::Ordering, mpsc::Receiver},
    time::{Duration, Instant},
};
use winit::{dpi::PhysicalSize, event_loop::ActiveEventLoop, window::Window};

pub enum State {
    Loading(Box<Loading>),
    Running(Box<Session>),
}
pub struct App {
    pub o: Opts,
    pub keys: Keys,
    pub state: Option<State>,
    pub(super) page: Option<Page>,
    pub(super) swap: Option<Arc<Swapchain>>,
    gpu: Option<Arc<Gpu>>,
    pub window: Option<Window>,
    pace: Pace,
    pub(super) display: Display,
    pub(super) desk: Desk,
    pub survey: bool,
    pub(super) outputs: (Receiver<[Vec<Pick>; 2]>, [Vec<Pick>; 2]),
    pub focused: bool,
    pub grabbed: bool,
    pub(super) stale: bool,
    alone: bool,
    work: f32,
    bench: Bench,
    hitches: Option<Recorder>,
    trail: Option<Trail>,
    pub result: Result<()>,
    #[cfg(feature = "dev")]
    dev: Option<crate::dev::Dev>,
}
impl App {
    pub fn new(o: Opts) -> Result<Self> {
        #[cfg(feature = "dev")]
        let dev = if o.dev { Some(crate::dev::Dev::start(&o.root, &o.game, crate::dev::By::Dev)?) } else { None };
        let notes = boot::notes_dir(&o.root);
        Ok(Self {
            hitches: o.hitches.then(|| Recorder::new(notes.join("hitches"))),
            trail: Some(Trail::new(&notes.join("crash"))),
            bench: Bench::after(o.after),
            o,
            keys: Keys::default(),
            state: None,
            page: None,
            swap: None,
            gpu: None,
            window: None,
            pace: Pace::default(),
            display: Display::default(),
            desk: Desk::default(),
            survey: true,
            outputs: (std::sync::mpsc::channel().1, Default::default()),
            focused: true,
            grabbed: false,
            stale: false,
            alone: false,
            work: 0.0,
            result: Ok(()),
            #[cfg(feature = "dev")]
            dev,
        })
    }
    pub fn open(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let mut a = Assets::open(&self.o.root, &self.o.game)?;
        let s = &mut a.desk.settings;
        if let Some(p) = &self.o.prefs {
            s.read(p).iter().for_each(|m| log::warn!("Settings: {m}"));
        }
        a.desk.player = crate::boot::finished().is_some();
        let quiet = crate::boot::finished().is_none() && !s.chosen("display.mode");
        self.o.mode = self.o.mode.or(quiet.then_some("window"));
        let ahead = Ahead::new(&self.o.root, &self.o.game, self.o.scene.as_deref(), Some(a.clone()))?;
        let w = Window::default_attributes()
            .with_title(&a.info.title)
            .with_inner_size(PhysicalSize::new(self.o.size[0], self.o.size[1]))
            .with_min_inner_size(PhysicalSize::new(640, 360));
        let win = el.create_window(super::dress(w))?;
        self.display.show(self.wish(&a.desk), &win);
        let gpu = boot::gpu(Some(el.display_handle()?.as_raw()), self.o.validate, &self.o.root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let z = win.inner_size();
        let swap = Swapchain::new(
            &gpu,
            win.display_handle()?.as_raw(),
            win.window_handle()?.as_raw(),
            (z.width, z.height),
            if self.o.vsync { Sync::On } else { Sync::Fast },
            false,
        )?;
        self.state = Some(State::Loading(Box::new(Loading::new(&gpu, &a, ahead, &self.o)?)));
        (self.window, self.gpu, self.swap) = (Some(win), Some(gpu), Some(Arc::new(swap)));
        self.desk = a.desk;
        self.ask_for_outputs();
        self.pace.reset();
        Ok(())
    }
    pub(super) fn wish(&self, d: &Desk) -> Display {
        let mut s = d.settings.clone();
        if let Some(m) = self.o.mode {
            let _ = s.set("display.mode", m.into());
        }
        Display::of(&s)
    }

    pub fn frame(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let Some(z) = self.window.as_ref().map(|w| w.inner_size()) else { return Ok(()) };
        let ([w, h], hidden) = ([z.width, z.height], z.width == 0 || z.height == 0);
        let least = self.least();
        let (real, dt) = self.pace.wait(least);
        if hidden {
            std::thread::sleep(Duration::from_millis(30));
        }
        match self.state {
            Some(State::Loading(_)) => {
                self.fit()?;
                self.load([w, h], hidden, dt)
            }
            Some(State::Running(_)) => self.play(el, [w, h], hidden, real, dt),
            None => Ok(()),
        }
    }
    fn apart(&self) -> bool {
        matches!(&self.state, Some(State::Running(s)) if s.apart && !self.o.dev)
    }
    fn fit(&mut self) -> Result<()> {
        if let Some(State::Running(s)) = &mut self.state {
            s.e.let_go()?;
        }
        let (Some(win), Some(swap)) = (&self.window, self.swap.as_mut().and_then(Arc::get_mut)) else {
            return Ok(());
        };
        let z = win.inner_size();
        let hidden = z.width == 0 || z.height == 0;
        if !hidden && (self.stale || swap.images.first().is_none_or(|i| i.w() != z.width || i.h() != z.height)) {
            swap.resize((z.width, z.height))?;
            self.stale = false;
            self.hitches.iter_mut().for_each(Recorder::skip);
            if let Some(State::Running(s)) = &mut self.state {
                s.rest();
            }
        }
        if !hidden && let Some(State::Running(s)) = &self.state {
            let on = s.e.r.upscaling.frames > 0;
            let got = swap.twice(on && !self.alone)?;
            if on && !got && !std::mem::replace(&mut self.alone, true) {
                log::warn!("No frame generation: this graphics card has no second queue that can show pictures");
            }
        }
        Ok(())
    }
    fn load(&mut self, [w, h]: [u32; 2], hidden: bool, dt: f32) -> Result<()> {
        let (Some(State::Loading(l)), Some(gpu)) = (&mut self.state, &self.gpu) else { return Ok(()) };
        self.stale |= l.frame(gpu, self.swap.as_deref().filter(|_| !hidden), dt, self.o.dev)?;
        let size = if hidden { self.o.size.map(|v| v.max(1)) } else { [w, h] };
        let next = match l.done().map(|x| begin(gpu, x, &self.o, size)).transpose() {
            Err(e) if self.o.dev => {
                l.error = Some(format!("{e:#}"));
                None
            }
            r => r?,
        };
        #[cfg(feature = "dev")]
        if l.error.is_some() && self.dev.as_mut().is_some_and(|d| d.touched()) {
            l.retry(gpu, &self.o);
        }
        if let Some(s) = next {
            self.state = Some(State::Running(Box::new(s)));
            self.pace.reset();
            self.keys.clear();
            log::info!("The game begins");
            self.first_start();
        }
        Ok(())
    }
    fn play(&mut self, el: &ActiveEventLoop, [w, h]: [u32; 2], hidden: bool, real: f32, dt: f32) -> Result<()> {
        let Some(State::Running(s)) = &mut self.state else { return Ok(()) };
        if !hidden {
            s.e.size = self.display.output([w, h]);
        }
        #[cfg(feature = "dev")]
        if let Some(d) = &mut self.dev {
            let t = std::time::Instant::now();
            if d.pump(s)? {
                el.exit();
                return Ok(());
            }
            if t.elapsed() > Duration::from_millis(3) {
                s.rest();
                self.hitches.iter_mut().for_each(Recorder::skip);
            }
        }
        if !self.o.dev && self.o.bench.is_none() {
            let stop = s.e.a.desk.settings.get("display.pause_in_background").on();
            s.paused = stop && rest::pauses(self.focused, s.e.game.world.borrow().seconds());
            s.e.hush(!self.focused);
        }
        let i = self.input(dt, hidden)?;
        let t = Instant::now();
        if !hidden {
            if let Some(State::Running(s)) = &mut self.state {
                s.play(i.clone());
            }
            self.fit()?;
        }
        let apart = self.apart();
        let (Some(State::Running(s)), Some(gpu)) = (&mut self.state, &self.gpu) else { return Ok(()) };
        if !hidden {
            let Some(swap) = &self.swap else { return Ok(()) };
            s.e.aside.window = apart.then(|| swap.clone());
            if self.o.bench.is_some() && self.bench.counts() && s.e.aside.sent.is_none() {
                s.e.aside.sent = Some(self.bench.sent(gpu));
            }
            s.e.aside.since = Some(t);
            self.survey |= std::mem::take(&mut s.e.applied.side);
            if s.e.prepares() {
                s.e.let_go()?;
                let page = match &mut self.page {
                    Some(p) => p,
                    p => p.insert(Page::new(&s.e.a)?),
                };
                let stage = page.advance(dt, false);
                self.stale |= page.draw(gpu, swap, stage, None)?;
                s.rest();
                self.hitches.iter_mut().for_each(Recorder::skip);
            } else {
                self.page = None;
                self.stale |= s.show(Some(swap), None)?;
            }
            s.seen();
            let work = t.elapsed().as_secs_f32() - gpu.waited.load(Ordering::Relaxed) as f32 * 1e-6;
            self.work = work.max(self.work * 0.95);
            if self.o.bench.is_some() {
                self.bench.shown(self.swap.iter().flat_map(|s| s.gaps()));
            }
        } else if !s.halts() {
            s.step(i);
        }
        let stopped = s.e.is_stopped();
        if let Some(t) = self.trail.as_mut().filter(|_| !stopped) {
            t.follow(&s.e.game);
        }
        match &mut self.hitches {
            Some(h) if hidden => {
                h.skip();
                s.rest();
            }
            Some(h) => h.frame(s, real),
            None => {}
        }
        if let Some(t) = self.o.bench {
            self.bench.push(s, real, t - self.bench.seconds());
            if self.bench.seconds() >= t && !el.exiting() {
                println!("{:#}", self.bench.finish(s, &self.o.root, [w, h]));
                gpu.messages.0.lock().iter().take(12).for_each(|m| println!("VULKAN: {m}"));
                self.o.frames.iter().try_for_each(|p| self.bench.save(p))?;
                el.exit();
            }
        }
        if s.e.game.world.borrow().quit {
            s.store(true);
            s.keep_prefs(true);
            el.exit();
        }
        if stopped {
            self.grab(false);
        }
        Ok(())
    }
}

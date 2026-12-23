//! Das Fenster und sein Bild für Bild: Größe, Takt, erst der Ladebildschirm, dann das Spiel.
use super::{
    Opts,
    bench::Bench,
    loading::{Loading, begin},
};
use crate::{boot, crash::Trail, hitch::Recorder, keys::Keys, session::Session};
use anyhow::Result;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use skald_core::assets::Assets;
use skald_gpu::{Gpu, Swapchain};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    dpi::PhysicalSize,
    event_loop::ActiveEventLoop,
    window::{Fullscreen, Window},
};

pub enum State {
    Loading(Box<Loading>),
    Running(Box<Session>),
}
pub struct App {
    pub o: Opts,
    pub keys: Keys,
    // Reihenfolge = Abbaureihenfolge
    pub state: Option<State>,
    swap: Option<Swapchain>,
    gpu: Option<Arc<Gpu>>,
    pub window: Option<Window>,
    last: Instant,
    dts: [f32; 4],
    pub focused: bool,
    pub grabbed: bool,
    /// Die Bilder des Fensters müssen neu angelegt werden
    stale: bool,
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
        let dev = if o.dev { Some(crate::dev::Dev::start(&o.root, &o.game)?) } else { None };
        let notes = boot::notes_dir(&o.root);
        Ok(Self {
            hitches: o.hitches.then(|| Recorder::new(notes.join("hitches"))),
            trail: Some(Trail::new(&notes.join("crash"))),
            o,
            keys: Keys::new(),
            state: None,
            swap: None,
            gpu: None,
            window: None,
            last: Instant::now(),
            dts: [1.0 / 60.0; 4],
            focused: true,
            grabbed: false,
            stale: false,
            bench: Bench::default(),
            result: Ok(()),
            #[cfg(feature = "dev")]
            dev,
        })
    }
    pub fn open(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let a = Assets::open(&self.o.root, &self.o.game)?;
        let mut w = Window::default_attributes()
            .with_title(&a.info.title)
            .with_inner_size(PhysicalSize::new(self.o.size[0], self.o.size[1]))
            .with_min_inner_size(PhysicalSize::new(640, 360));
        if self.o.fullscreen {
            w = w.with_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        let win = el.create_window(w)?;
        let gpu = boot::gpu(Some(el.display_handle()?.as_raw()), self.o.validate, &self.o.root)?;
        log::info!("{} ({})", gpu.limits.name, gpu.limits.driver);
        let z = win.inner_size();
        let swap = Swapchain::new(
            &gpu,
            win.display_handle()?.as_raw(),
            win.window_handle()?.as_raw(),
            (z.width, z.height),
            self.o.vsync,
        )?;
        self.state = Some(State::Loading(Box::new(Loading::new(&gpu, &a, &self.o)?)));
        (self.window, self.gpu, self.swap) = (Some(win), Some(gpu), Some(swap));
        self.last = Instant::now();
        Ok(())
    }

    pub fn frame(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let Some([w, h]) = self.fit()? else { return Ok(()) };
        let hidden = w == 0 || h == 0;
        let (real, dt) = self.pace();
        if hidden {
            std::thread::sleep(Duration::from_millis(30));
        }
        match self.state {
            Some(State::Loading(_)) => self.load([w, h], hidden, dt),
            Some(State::Running(_)) => self.play(el, [w, h], hidden, real, dt),
            None => Ok(()),
        }
    }
    /// Bilder an die Größe des Fensters anpassen. Rückgabe: seine Größe, `None` ohne Fenster.
    fn fit(&mut self) -> Result<Option<[u32; 2]>> {
        let (Some(win), Some(swap)) = (&self.window, &mut self.swap) else { return Ok(None) };
        let z = win.inner_size();
        let hidden = z.width == 0 || z.height == 0;
        if !hidden && (self.stale || swap.images.first().is_some_and(|i| i.w() != z.width || i.h() != z.height)) {
            swap.resize((z.width, z.height))?;
            self.stale = false;
            self.hitches.iter_mut().for_each(Recorder::skip);
        }
        Ok(Some([z.width, z.height]))
    }
    /// Auf den nächsten Zeitpunkt warten. Rückgabe: echter Bildabstand (ms) und geglätteter Schritt (s).
    fn pace(&mut self) -> (f32, f32) {
        // Ohne sichtbares Fenster bremst kein Bildschirm: der Ladebildschirm darf dem Laden nicht die
        // Grafikkarte wegnehmen, und im Hintergrund soll das Spiel nicht heizen
        let least = match &self.state {
            // Ein schlafender oder ferner Bildschirm hält jede Ausgabe lange auf, und solange wartet auch das Laden
            Some(State::Loading(l)) => (1.0 / 30.0f32).max(l.wait * 8.0),
            _ if !self.focused && !self.o.dev && self.o.bench.is_none() => 1.0 / 30.0,
            _ => 0.0,
        };
        std::thread::sleep(Duration::from_secs_f32((least - self.last.elapsed().as_secs_f32()).max(0.0)));
        let dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        let real = dt * 1000.0;
        // Vier Bilder mitteln: gleichmäßige Schritte statt Zittern durch das Betriebssystem
        self.dts.rotate_left(1);
        self.dts[3] = dt.clamp(1.0 / 500.0, 1.0 / 20.0);
        (real, self.dts.iter().sum::<f32>() / 4.0)
    }
    fn load(&mut self, [w, h]: [u32; 2], hidden: bool, dt: f32) -> Result<()> {
        let (Some(State::Loading(l)), Some(gpu)) = (&mut self.state, &self.gpu) else { return Ok(()) };
        self.stale |= l.frame(gpu, self.swap.as_ref().filter(|_| !hidden), dt, self.o.dev)?;
        let next = match l.done().map(|x| begin(gpu, x, &self.o, [w.max(1), h.max(1)])).transpose() {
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
            self.last = Instant::now();
            self.keys.clear();
            if !self.o.dev && self.o.bench.is_none() {
                self.grab(true);
            }
        }
        Ok(())
    }
    fn play(&mut self, el: &ActiveEventLoop, [w, h]: [u32; 2], hidden: bool, real: f32, dt: f32) -> Result<()> {
        let (Some(State::Running(s)), Some(gpu)) = (&mut self.state, &self.gpu) else { return Ok(()) };
        s.e.size = [w.max(1), h.max(1)];
        #[cfg(feature = "dev")]
        if let Some(d) = &mut self.dev {
            let t = Instant::now();
            if d.pump(s)? {
                el.exit();
                return Ok(());
            }
            // Ein Befehl oder eine geänderte Datei darf dauern
            if t.elapsed() > Duration::from_millis(3) {
                self.hitches.iter_mut().for_each(Recorder::skip);
            }
        }
        if !self.o.dev && self.o.bench.is_none() {
            s.paused = !self.focused;
        }
        let i = self.keys.take(dt);
        if !hidden {
            self.stale |= s.frame(i, self.swap.as_ref())?;
        } else if !s.paused {
            s.step(i);
        }
        if let Some(t) = &mut self.trail {
            t.follow(&s.e.game);
        }
        match &mut self.hitches {
            Some(h) if hidden => h.skip(),
            Some(h) => h.frame(s, real),
            None => {}
        }
        if let Some(t) = self.o.bench {
            self.bench.push(s, real);
            if self.bench.seconds() >= t && !el.exiting() {
                println!("{:#}", self.bench.report(&gpu.limits.name, [w, h]));
                el.exit();
            }
        }
        if s.e.game.world.borrow().quit {
            s.store(true);
            el.exit();
        }
        Ok(())
    }
}

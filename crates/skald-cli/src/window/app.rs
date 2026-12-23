//! Das Fenster und sein Bild für Bild: Größe, Takt, erst der Ladebildschirm, dann das Spiel.
use super::{
    Opts,
    bench::Bench,
    loading::{Loading, begin},
};
use crate::{boot, keys::Keys, session::Session};
use anyhow::Result;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use skald_core::assets::Assets;
use skald_gpu::{Gpu, Swapchain};
use std::{
    sync::{Arc, atomic::Ordering},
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
    /// Diese Karte kann keine Zwischenbilder zeigen
    alone: bool,
    /// So lange dauerte es zuletzt von der Eingabe bis zum Abschicken (s), großzügig geschätzt
    work: f32,
    bench: Bench,
    pub result: Result<()>,
    #[cfg(feature = "dev")]
    dev: Option<crate::dev::Dev>,
}
impl App {
    pub fn new(o: Opts) -> Result<Self> {
        #[cfg(feature = "dev")]
        let dev = if o.dev { Some(crate::dev::Dev::start(&o.root, &o.game)?) } else { None };
        Ok(Self {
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
            alone: false,
            work: 0.0,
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
    /// Alles Warten auf Karte und Bildschirm, bevor die nächste Eingabe gelesen wird: Was in dieser Zeit gedrückt
    /// wird, gehört noch zum nächsten Bild
    pub fn rest(&mut self) -> Result<()> {
        let (Some(gpu), Some(swap), Some(State::Running(s))) = (&self.gpu, &self.swap, &self.state) else {
            return Ok(());
        };
        swap.catch_up();
        if !s.e.r.quality.low_latency {
            return Ok(());
        }
        gpu.rest(Duration::from_secs_f32(self.work.min(0.1)))?;
        if self.stale { Ok(()) } else { swap.early() }
    }
    /// Bilder an die Größe des Fensters anpassen. Rückgabe: seine Größe, `None` ohne Fenster.
    fn fit(&mut self) -> Result<Option<[u32; 2]>> {
        let (Some(win), Some(swap)) = (&self.window, &mut self.swap) else { return Ok(None) };
        let z = win.inner_size();
        let hidden = z.width == 0 || z.height == 0;
        if !hidden && (self.stale || swap.images.first().is_some_and(|i| i.w() != z.width || i.h() != z.height)) {
            swap.resize((z.width, z.height))?;
            self.stale = false;
        }
        if !hidden && let Some(State::Running(s)) = &self.state {
            let on = s.e.r.quality.frame_generation;
            let got = swap.twice(on && !self.alone)?;
            if on && !got && !std::mem::replace(&mut self.alone, true) {
                log::warn!("No frame generation: this graphics card has no second queue that can show pictures");
            }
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
        if let Some(d) = &mut self.dev
            && d.pump(s)?
        {
            el.exit();
            return Ok(());
        }
        if !self.o.dev && self.o.bench.is_none() {
            s.paused = !self.focused;
        }
        let (i, t) = (self.keys.take(dt), Instant::now());
        if !hidden {
            self.stale |= s.frame(i, self.swap.as_ref())?;
            // Ein Ausreißer nach oben zählt sofort, kürzer wird es nur langsam
            let work = t.elapsed().as_secs_f32() - gpu.waited.load(Ordering::Relaxed) as f32 * 1e-6;
            self.work = work.max(self.work * 0.95);
            if self.o.bench.is_some() {
                self.bench.sent(gpu, t);
                self.bench.gaps.extend(self.swap.iter().flat_map(|s| s.gaps()));
            }
        } else if !s.paused {
            s.step(i);
        }
        if let Some(t) = self.o.bench {
            self.bench.push(s, real);
            if self.bench.seconds() >= t && !el.exiting() {
                println!("{:#}", self.bench.report(&gpu.limits.name, [w, h]));
                gpu.messages.0.lock().iter().take(12).for_each(|m| println!("VULKAN: {m}"));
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

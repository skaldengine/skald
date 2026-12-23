//! Das Fenster und sein Bild für Bild: Größe, Takt, erst der Ladebildschirm, dann das Spiel.
use super::{
    Opts,
    bench::Bench,
    display::Display,
    loading::{Loading, begin},
    pace::Pace,
};
use crate::{boot, crash::Trail, hitch::Recorder, keys::Keys, session::Session};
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
    // Reihenfolge = Abbaureihenfolge
    pub state: Option<State>,
    /// Geteilt, solange nebenher gezeichnet wird
    pub(super) swap: Option<Arc<Swapchain>>,
    gpu: Option<Arc<Gpu>>,
    pub window: Option<Window>,
    pace: Pace,
    pub(super) display: Display,
    /// Einstellungen vor dem Laden, danach gehören sie dem Spiel
    pub(super) desk: Desk,
    /// Bildschirme, Tasten und Hochskalierer müssen neu aufgelistet werden
    pub survey: bool,
    /// Tonausgänge, sobald sie feststehen
    pub(super) outputs: (Receiver<Vec<Pick>>, Vec<Pick>),
    pub focused: bool,
    pub grabbed: bool,
    /// Die Bilder des Fensters müssen neu angelegt werden
    pub(super) stale: bool,
    /// Diese Karte kann keine Zwischenbilder zeigen
    alone: bool,
    /// So lange dauerte es zuletzt von der Eingabe bis zum Abschicken (s), großzügig geschätzt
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
        let dev = if o.dev { Some(crate::dev::Dev::start(&o.root, &o.game)?) } else { None };
        let notes = boot::notes_dir(&o.root);
        Ok(Self {
            hitches: o.hitches.then(|| Recorder::new(notes.join("hitches"))),
            trail: Some(Trail::new(&notes.join("crash"))),
            o,
            keys: Keys::default(),
            state: None,
            swap: None,
            gpu: None,
            window: None,
            pace: Pace::default(),
            display: Display::default(),
            desk: Desk::default(),
            survey: true,
            outputs: (std::sync::mpsc::channel().1, vec![]),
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
        let mut a = Assets::open(&self.o.root, &self.o.game)?;
        let s = &mut a.desk.settings;
        if let Some(p) = &self.o.prefs {
            s.read(p).iter().for_each(|m| log::warn!("Settings: {m}"));
        }
        a.desk.player = crate::boot::finished().is_some();
        // Beim Entwickeln ein Fenster, es sei denn, jemand hat etwas anderes gewählt
        let quiet = crate::boot::finished().is_none() && !s.chosen("display.mode");
        self.o.mode = self.o.mode.or(quiet.then_some("window"));
        let w = Window::default_attributes()
            .with_title(&a.info.title)
            .with_inner_size(PhysicalSize::new(self.o.size[0], self.o.size[1]))
            .with_min_inner_size(PhysicalSize::new(640, 360));
        let win = el.create_window(w)?;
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
        self.state = Some(State::Loading(Box::new(Loading::new(&gpu, &a, &self.o)?)));
        (self.window, self.gpu, self.swap) = (Some(win), Some(gpu), Some(Arc::new(swap)));
        self.desk = a.desk;
        self.ask_for_outputs();
        self.pace.reset();
        Ok(())
    }
    /// Fenster, wie es sein soll: eingestellt oder von der Kommandozeile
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
    /// Alles Warten auf Karte und Bildschirm, bevor die nächste Eingabe gelesen wird: Was in dieser Zeit gedrückt
    /// wird, gehört noch zum nächsten Bild
    pub fn rest(&mut self) -> Result<()> {
        let (Some(gpu), Some(swap), Some(State::Running(_))) = (&self.gpu, &self.swap, &self.state) else {
            return Ok(());
        };
        if self.apart() {
            // Der Prozessor hinkt hinterher, da gibt es nichts abzuwarten
            gpu.rested.store(0, Ordering::Relaxed);
            return Ok(());
        }
        swap.catch_up();
        if !self.desk.settings.get("display.low_latency").on() {
            return Ok(());
        }
        gpu.rest(Duration::from_secs_f32(self.work.min(0.1)))?;
        if self.stale { Ok(()) } else { swap.early() }
    }
    /// Zeichnet das Spiel gerade nebenher?
    fn apart(&self) -> bool {
        matches!(&self.state, Some(State::Running(s)) if s.apart && !self.o.dev)
    }
    /// Bilder an die Größe des Fensters anpassen. Erst, wenn nichts mehr hineinzeichnet
    fn fit(&mut self) -> Result<()> {
        if let Some(State::Running(s)) = &mut self.state {
            s.e.let_go()?;
        }
        let (Some(win), Some(swap)) = (&self.window, self.swap.as_mut().and_then(Arc::get_mut)) else {
            return Ok(());
        };
        let z = win.inner_size();
        let hidden = z.width == 0 || z.height == 0;
        if !hidden && (self.stale || swap.images.first().is_some_and(|i| i.w() != z.width || i.h() != z.height)) {
            swap.resize((z.width, z.height))?;
            self.stale = false;
            self.hitches.iter_mut().for_each(Recorder::skip);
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
    /// Kürzester Abstand zwischen zwei Bildern (s)
    fn least(&self) -> f32 {
        match &self.state {
            // Ohne sichtbares Fenster bremst kein Bildschirm: der Ladebildschirm darf dem Laden nicht die
            // Grafikkarte wegnehmen. Ein schlafender oder ferner Bildschirm hält jede Ausgabe lange auf, und
            // solange wartet auch das Laden
            Some(State::Loading(l)) => (1.0 / 30.0f32).max(l.wait * 8.0),
            Some(State::Running(s)) if self.o.bench.is_none() => {
                let get = |k: &str| s.e.a.desk.settings.get(k).num();
                let limit = get("display.fps_limit");
                // Im Hintergrund soll das Spiel nicht heizen
                let back = if self.focused || self.o.dev { 0.0 } else { get("display.background_fps").max(1.0) };
                [limit, back].iter().filter(|f| **f > 0.0).map(|f| 1.0 / f).fold(0.0, f32::max)
            }
            _ => 0.0,
        }
    }
    fn load(&mut self, [w, h]: [u32; 2], hidden: bool, dt: f32) -> Result<()> {
        let (Some(State::Loading(l)), Some(gpu)) = (&mut self.state, &self.gpu) else { return Ok(()) };
        self.stale |= l.frame(gpu, self.swap.as_deref().filter(|_| !hidden), dt, self.o.dev)?;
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
            self.pace.reset();
            self.keys.clear();
            self.first_start()?;
        }
        Ok(())
    }
    fn play(&mut self, el: &ActiveEventLoop, [w, h]: [u32; 2], hidden: bool, real: f32, dt: f32) -> Result<()> {
        let Some(State::Running(s)) = &mut self.state else { return Ok(()) };
        s.e.size = self.display.output([w.max(1), h.max(1)]);
        #[cfg(feature = "dev")]
        if let Some(d) = &mut self.dev {
            let t = std::time::Instant::now();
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
            let stop = s.e.a.desk.settings.get("display.pause_in_background").on();
            s.paused = !self.focused && stop;
            s.e.hush(!self.focused);
        }
        let i = self.input(dt)?;
        let t = Instant::now();
        if !hidden {
            if let Some(State::Running(s)) = &mut self.state {
                s.play(i);
            }
            self.fit()?;
        }
        let apart = self.apart();
        let (Some(State::Running(s)), Some(gpu)) = (&mut self.state, &self.gpu) else { return Ok(()) };
        if !hidden {
            let Some(swap) = &self.swap else { return Ok(()) };
            s.e.aside.window = apart.then(|| swap.clone());
            if self.o.bench.is_some() && s.e.aside.sent.is_none() {
                s.e.aside.sent = Some(self.bench.sent(gpu));
            }
            s.e.aside.since = Some(t);
            self.stale |= s.show(Some(swap), None)?;
            // Ein Ausreißer nach oben zählt sofort, kürzer wird es nur langsam
            let work = t.elapsed().as_secs_f32() - gpu.waited.load(Ordering::Relaxed) as f32 * 1e-6;
            self.work = work.max(self.work * 0.95);
            if self.o.bench.is_some() {
                self.bench.gaps.extend(self.swap.iter().flat_map(|s| s.gaps()));
            }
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
                println!("{:#}", self.bench.finish(s, &self.o.root, [w, h]));
                gpu.messages.0.lock().iter().take(12).for_each(|m| println!("VULKAN: {m}"));
                el.exit();
            }
        }
        if s.e.game.world.borrow().quit {
            s.store(true);
            s.keep_prefs(true);
            el.exit();
        }
        Ok(())
    }
}

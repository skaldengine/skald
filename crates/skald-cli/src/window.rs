//! Spielfenster: Ladebildschirm, während Shader und Modelle vorbereitet werden, danach das laufende Spiel.
use crate::{
    boot,
    engine::Engine,
    keys::Keys,
    session::{STAGES, Session},
};
use anyhow::{Context, Result};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use skald_core::{
    assets::Assets,
    ui::{Text, Ui},
};
use skald_gpu::{Gpu, Image, ImageDesc, Swapchain, Use, vk};
use skald_render::{LOAD, Renderer};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};

pub struct Opts {
    pub root: PathBuf,
    pub game: String,
    pub scene: Option<String>,
    pub validate: bool,
    pub fullscreen: bool,
    pub size: [u32; 2],
    pub vsync: bool,
    pub save: Option<PathBuf>,
    pub dev: bool,
    pub mute: bool,
    /// So viele Sekunden messen, das Ergebnis ausgeben und beenden
    pub bench: Option<f32>,
}
/// Messlauf: jedes Bild einzeln, denn Mittelwerte verstecken Ruckler
#[derive(Default)]
struct Bench {
    /// Bildabstand, CPU, GPU (ms), Auflösung
    frames: Vec<[f32; 4]>,
}
impl Bench {
    fn report(&self, gpu: &str, size: [u32; 2]) -> serde_json::Value {
        let n = self.frames.len().max(1) as f32;
        let avg = |i: usize| self.frames.iter().map(|f| f[i]).sum::<f32>() / n;
        let mut t: Vec<f32> = self.frames.iter().map(|f| f[0]).collect();
        t.sort_by(|a, b| b.total_cmp(a));
        let k = (t.len() / 100).max(1).min(t.len());
        let low = t[..k].iter().sum::<f32>() / k.max(1) as f32;
        let r = |v: f32| (v as f64 * 100.0).round() / 100.0;
        serde_json::json!({
            "gpu": gpu, "output": size, "seconds": r(avg(0) * n / 1000.0), "frames": self.frames.len(),
            "fps": r(1000.0 / avg(0).max(1e-3)), "fps_1_percent_low": r(1000.0 / low.max(1e-3)), "slowest_frame_ms": r(t.first().copied().unwrap_or(0.0)),
            "cpu_ms": r(avg(1)), "gpu_ms": r(avg(2)), "render_scale": r(avg(3)),
        })
    }
}
type Loaded = Result<(Assets, Renderer)>;
enum State {
    Loading {
        job: Option<JoinHandle<Loaded>>,
        ready: Option<(Assets, Renderer)>,
        error: Option<String>,
        screen: Box<Screen>,
        shown: f32,
        fade: f32,
    },
    Running(Box<Session>),
}
struct App {
    o: Opts,
    keys: Keys,
    // Reihenfolge = Abbaureihenfolge
    state: Option<State>,
    swap: Option<Swapchain>,
    gpu: Option<Arc<Gpu>>,
    window: Option<Window>,
    last: Instant,
    /// So lange hat die letzte Ausgabe des Ladebildschirms gedauert (s)
    wait: f32,
    dts: [f32; 4],
    focused: bool,
    grabbed: bool,
    stale: bool,
    bench: Bench,
    result: Result<()>,
    #[cfg(feature = "dev")]
    dev: Option<crate::dev::Dev>,
}

pub fn run(o: Opts) -> Result<()> {
    let ev = EventLoop::new()?;
    ev.set_control_flow(ControlFlow::Poll);
    #[cfg(feature = "dev")]
    let dev = if o.dev { Some(crate::dev::Dev::start(&o.root, &o.game)?) } else { None };
    let mut app = App {
        o,
        keys: Keys::new(),
        state: None,
        swap: None,
        gpu: None,
        window: None,
        last: Instant::now(),
        wait: 0.0,
        dts: [1.0 / 60.0; 4],
        focused: true,
        grabbed: false,
        stale: false,
        bench: Bench::default(),
        result: Ok(()),
        #[cfg(feature = "dev")]
        dev,
    };
    ev.run_app(&mut app)?;
    if let Some(State::Running(s)) = &mut app.state {
        s.store(true);
    }
    app.result
}

impl App {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let a = Assets::open(&self.o.root, &self.o.game)?;
        let mut w = Window::default_attributes()
            .with_title(&a.info.title)
            .with_inner_size(winit::dpi::PhysicalSize::new(self.o.size[0], self.o.size[1]))
            .with_min_inner_size(winit::dpi::PhysicalSize::new(640, 360));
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
        let screen = Box::new(Screen::new(&gpu, &a)?);
        self.state = Some(State::Loading {
            job: Some(self.load(&gpu)),
            ready: None,
            error: None,
            screen,
            shown: 0.0,
            fade: 0.0,
        });
        (self.window, self.gpu, self.swap) = (Some(win), Some(gpu), Some(swap));
        self.last = Instant::now();
        Ok(())
    }
    fn load(&self, gpu: &Arc<Gpu>) -> JoinHandle<Loaded> {
        let (gpu, root, game, scene) = (gpu.clone(), self.o.root.clone(), self.o.game.clone(), self.o.scene.clone());
        LOAD.begin(0, 1);
        std::thread::Builder::new()
            .name("laden".into())
            .stack_size(8 << 20)
            .spawn(move || Engine::load(&gpu, &root, &game, scene.as_deref()))
            .expect("Thread")
    }
    fn grab(&mut self, on: bool) {
        let Some(w) = &self.window else { return };
        if on == self.grabbed {
            return;
        }
        let ok = if on {
            w.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            w.set_cursor_grab(CursorGrabMode::None)
        };
        self.grabbed = on && ok.is_ok();
        w.set_cursor_visible(!self.grabbed);
    }
    fn frame(&mut self, el: &ActiveEventLoop) -> Result<()> {
        let (Some(win), Some(swap), Some(gpu)) = (&self.window, &mut self.swap, &self.gpu) else { return Ok(()) };
        let z = win.inner_size();
        let hidden = z.width == 0 || z.height == 0;
        if !hidden && (self.stale || swap.images.first().is_some_and(|i| i.w() != z.width || i.h() != z.height)) {
            swap.resize((z.width, z.height))?;
            self.stale = false;
        }
        // Ohne sichtbares Fenster bremst kein Bildschirm: der Ladebildschirm darf dem Laden nicht die
        // Grafikkarte wegnehmen, und im Hintergrund soll das Spiel nicht heizen
        let least = match &self.state {
            // Ein schlafender oder ferner Bildschirm hält jede Ausgabe lange auf, und solange wartet auch das Laden
            Some(State::Loading { .. }) => (1.0 / 30.0f32).max(self.wait * 8.0),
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
        let dt = self.dts.iter().sum::<f32>() / 4.0;
        if hidden {
            std::thread::sleep(Duration::from_millis(30));
        }
        let mut next = None;
        match self.state.as_mut() {
            None => {}
            Some(State::Loading { job, ready, error, screen, shown, fade }) => {
                if job.as_ref().is_some_and(|j| j.is_finished()) {
                    match job.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("Loading crashed"))) {
                        Ok(r) => *ready = Some(r),
                        Err(e) if self.o.dev => {
                            log::error!("{e:#}");
                            *error = Some(format!("{e:#}"));
                        }
                        Err(e) => return Err(e),
                    }
                }
                // Balken: jeder Abschnitt hat einen festen Anteil und läuft nie rückwärts
                let (s, d, t) = LOAD.get();
                const PART: [f32; 6] = [0.0, 0.03, 0.30, 0.62, 0.97, 1.0];
                let s = (s as usize).min(4);
                let goal = if ready.is_some() {
                    1.0
                } else {
                    PART[s] + (PART[s + 1] - PART[s]) * (d as f32 / t as f32).min(1.0)
                };
                *shown = shown.max(*shown + (goal - *shown) * (1.0 - (-9.0 * dt).exp()));
                let leaving = ready.is_some() && *shown > 0.985;
                *fade = (*fade + if leaving { -dt / 0.45 } else { dt / 0.5 }).clamp(0.0, 1.0);
                if !hidden {
                    let t = Instant::now();
                    self.stale |= screen.draw(
                        gpu,
                        swap,
                        *shown,
                        *fade,
                        if ready.is_some() { "Ready" } else { STAGES[s] },
                        error.as_deref(),
                    )?;
                    self.wait = t.elapsed().as_secs_f32().min(0.5);
                }
                if leaving && *fade <= 0.0 {
                    let (a, r) = ready.take().unwrap();
                    let store = self.o.save.as_deref().map(Session::load_store).unwrap_or_default();
                    match Engine::new(
                        gpu.clone(),
                        a,
                        r,
                        self.o.scene.as_deref(),
                        [z.width.max(1), z.height.max(1)],
                        store,
                    ) {
                        Ok(mut e) => {
                            e.gentle = true;
                            if !self.o.mute {
                                e.audio = skald_core::audio::Audio::open(&e.a.sounds());
                            }
                            // Große Fenster beginnen mit kleinerem Anteil und arbeiten sich hoch, statt ruckelnd zu beginnen
                            let k = e.r.quality.scale * (1080.0 / z.height.max(1) as f32).min(1.0);
                            e.r.quality.scale = k.max(0.45);
                            let mut s = Session::new(e);
                            s.save = self.o.save.clone();
                            next = Some(State::Running(Box::new(s)));
                        }
                        Err(e) if self.o.dev => *error = Some(format!("{e:#}")),
                        Err(e) => return Err(e),
                    }
                }
                #[cfg(feature = "dev")]
                if error.is_some() && self.dev.as_mut().is_some_and(|d| d.touched()) {
                    // Fehler vermutlich behoben: noch einmal von vorn
                    (*error, *shown) = (None, 0.0);
                    let (g, r, n, c) = (gpu.clone(), self.o.root.clone(), self.o.game.clone(), self.o.scene.clone());
                    *job = Some(std::thread::spawn(move || Engine::load(&g, &r, &n, c.as_deref())));
                }
            }
            Some(State::Running(s)) => {
                s.e.size = [z.width.max(1), z.height.max(1)];
                #[cfg(feature = "dev")]
                if let Some(d) = &mut self.dev {
                    if d.pump(s)? {
                        el.exit();
                        return Ok(());
                    }
                }
                if !self.o.dev && self.o.bench.is_none() {
                    s.paused = !self.focused;
                }
                let i = self.keys.take(dt);
                if hidden {
                    if !s.paused {
                        s.step(i);
                    }
                } else {
                    self.stale |= s.frame(i, Some(swap))?;
                }
                if let Some(t) = self.o.bench {
                    let m = s.meter.avg(1);
                    // Die ersten Bilder nach dem Laden gehören nicht zum Spiel
                    if s.meter.frames.len() > 30 || !self.bench.frames.is_empty() {
                        self.bench.frames.push([real, m[1], m[2], s.e.r.quality.scale]);
                    }
                    if self.bench.frames.iter().map(|f| f[0]).sum::<f32>() >= t * 1000.0 && !el.exiting() {
                        println!("{:#}", self.bench.report(&gpu.limits.name, [z.width, z.height]));
                        el.exit();
                    }
                }
                if s.e.game.world.borrow().quit {
                    s.store(true);
                    el.exit();
                }
            }
        }
        if let Some(n) = next {
            self.state = Some(n);
            self.last = Instant::now();
            self.keys.clear();
            if !self.o.dev && self.o.bench.is_none() {
                self.grab(true);
            }
        }
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_none()
            && let Err(e) = self.open(el)
        {
            self.result = Err(e);
            el.exit();
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Focused(f) => {
                self.focused = f;
                if !f {
                    self.keys.clear();
                    self.grab(false);
                } else if !self.o.dev && matches!(self.state, Some(State::Running(_))) {
                    self.grab(true);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                // Der erste Klick fängt nur die Maus ein
                if down && !self.grabbed && matches!(self.state, Some(State::Running(_))) {
                    self.grab(true);
                } else {
                    self.keys.button(button, down);
                }
            }
            WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                let PhysicalKey::Code(k) = event.physical_key else { return };
                let down = event.state == ElementState::Pressed;
                if down {
                    match k {
                        KeyCode::F11 => {
                            let w = self.window.as_ref().unwrap();
                            w.set_fullscreen(if w.fullscreen().is_some() {
                                None
                            } else {
                                Some(Fullscreen::Borderless(None))
                            });
                        }
                        KeyCode::Escape if self.o.dev => self.grab(false),
                        _ => {}
                    }
                    if let Some(State::Running(s)) = &mut self.state {
                        match k {
                            KeyCode::F1 => s.overlay = (s.overlay + 1) % 3,
                            KeyCode::F2 if self.o.dev => s.paused = !s.paused,
                            _ => {}
                        }
                    }
                }
                self.keys.key(k, down);
            }
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = e
            && self.grabbed
        {
            self.keys.moved(delta.0, delta.1);
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Err(e) = self.frame(el) {
            self.result = Err(e);
            el.exit();
        }
    }
}

/// Ladebildschirm. Auf der CPU gemalt, weil es zu diesem Zeitpunkt noch keine fertigen Shader gibt.
struct Screen {
    img: Option<Image>,
    back: Vec<u8>,
    px: Vec<u8>,
    size: [u32; 2],
    ui: Ui,
    font: Option<(Vec<u8>, u32, u32)>,
    title: String,
}
impl Screen {
    fn new(_gpu: &Arc<Gpu>, a: &Assets) -> Result<Self> {
        let png = a.cook.source("font.png");
        let font = if png.exists() {
            let i = image::open(&png).context("font.png")?.to_luma8();
            Some((i.as_raw().clone(), i.width(), i.height()))
        } else {
            skald_asset::Texture::load(&a.cook.cooked.join("font.skt")).ok().map(|t| (t.data, t.size[0], t.size[1]))
        };
        Ok(Self {
            img: None,
            back: vec![],
            px: vec![],
            size: [0; 2],
            ui: Ui::new(a.font.clone()),
            font,
            title: a.info.title.clone(),
        })
    }
    fn draw(
        &mut self,
        gpu: &Arc<Gpu>,
        swap: &Swapchain,
        k: f32,
        fade: f32,
        stage: &str,
        error: Option<&str>,
    ) -> Result<bool> {
        let win = swap.images.first().map_or([1280, 720], |i| [i.w(), i.h()]);
        // Höchstens 1080 Zeilen malen, der Rest wird vergrößert
        let s = (1080.0 / win[1] as f32).min(1.0);
        let size = [(win[0] as f32 * s) as u32, (win[1] as f32 * s) as u32];
        if self.size != size {
            self.size = size;
            self.back = backdrop(size[0], size[1]);
            if let Some(o) = self.img.replace(gpu.image(&ImageDesc::d2(
                "loading screen",
                vk::Format::R8G8B8A8_UNORM,
                size[0],
                size[1],
            ))?) {
                gpu.destroy_image(o);
            }
        }
        self.px.clone_from(&self.back);
        let ui = &mut self.ui;
        ui.begin(size);
        let c = ui.width / 2.0;
        let gold = [0.93, 0.78, 0.5, 1.0];
        ui.text(
            c,
            540.0,
            &self.title,
            Text { size: 86.0, align: 0.5, spacing: 14.0, color: [0.93, 0.95, 1.0, 1.0], shadow: 0.0 },
        );
        ui.rect(c - 260.0, 640.0, 520.0, 3.0, [0.3, 0.34, 0.42, 1.0], 1.5, 0.0);
        ui.rect(c - 260.0, 640.0, (520.0 * k).max(3.0), 3.0, gold, 1.5, 0.0);
        ui.text(
            c,
            690.0,
            stage,
            Text { size: 17.0, align: 0.5, spacing: 3.0, color: [0.6, 0.66, 0.76, 1.0], shadow: 0.0 },
        );
        if let Some(e) = error {
            ui.rect(c - 700.0, 740.0, 1400.0, 300.0, [0.22, 0.04, 0.04, 1.0], 12.0, 0.0);
            let rows: Vec<String> = e.lines().flat_map(|l| ui.font.wrap(l, 15.0, 1340.0)).take(9).collect();
            for (i, l) in rows.iter().enumerate() {
                ui.text(c - 670.0, 780.0 + i as f32 * 28.0, l, Text { size: 15.0, shadow: 0.0, ..Default::default() });
            }
        }
        let items = std::mem::take(&mut self.ui.items);
        for i in &items {
            self.paint(i.rect, i.uv, i.color, i.kind);
        }
        if fade < 1.0 {
            let f = (fade * fade * (3.0 - 2.0 * fade) * 256.0) as u32;
            self.px.iter_mut().for_each(|p| *p = (*p as u32 * f >> 8) as u8);
        }
        let cmd = gpu.begin()?;
        let img = self.img.as_ref().unwrap();
        cmd.fill_image(img, &self.px);
        let Some(i) = swap.acquire(&cmd)? else {
            gpu.submit(cmd, None)?;
            return Ok(true);
        };
        let dst = &swap.images[i as usize];
        cmd.discard(dst);
        cmd.blit(img, dst);
        cmd.using(dst, Use::Present);
        gpu.submit(cmd, Some((swap, i)))
    }
    fn paint(&mut self, r: [f32; 4], uv: [f32; 4], color: [f32; 4], kind: u32) {
        let [w, h] = self.size;
        let (x0, y0) = (r[0].floor().max(0.0) as u32, r[1].floor().max(0.0) as u32);
        let (x1, y1) = (((r[0] + r[2]).ceil().max(0.0) as u32).min(w), ((r[1] + r[3]).ceil().max(0.0) as u32).min(h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v) = ((x as f32 + 0.5 - r[0]) / r[2], (y as f32 + 0.5 - r[1]) / r[3]);
                let a = if kind == 1 {
                    let Some((f, fw, fh)) = &self.font else { return };
                    let (u, v) =
                        (uv[0] + (uv[2] - uv[0]) * u.clamp(0.0, 1.0), uv[1] + (uv[3] - uv[1]) * v.clamp(0.0, 1.0));
                    let (tx, ty) = ((u * *fw as f32 - 0.5).max(0.0), (v * *fh as f32 - 0.5).max(0.0));
                    let g = |x: u32, y: u32| f[(y.min(fh - 1) * fw + x.min(fw - 1)) as usize] as f32 / 255.0;
                    let (i, j, p, q) = (tx as u32, ty as u32, tx.fract(), ty.fract());
                    let d = (g(i, j) * (1.0 - p) + g(i + 1, j) * p) * (1.0 - q)
                        + (g(i, j + 1) * (1.0 - p) + g(i + 1, j + 1) * p) * q;
                    // Breite des Übergangs: ein Bildpunkt
                    let e = ((uv[2] - uv[0]) * *fw as f32 / r[2] / 16.0).clamp(0.01, 0.4);
                    ((d - 0.5) / e + 0.5).clamp(0.0, 1.0)
                } else {
                    let c = |t: f32, n: f32| (t * n + 0.5).min((1.0 - t) * n + 0.5).clamp(0.0, 1.0);
                    c(u, r[2]) * c(v, r[3])
                } * color[3];
                let o = ((y * w + x) * 4) as usize;
                for c in 0..3 {
                    self.px[o + c] = (self.px[o + c] as f32 * (1.0 - a) + color[c] * 255.0 * a) as u8;
                }
            }
        }
    }
}
/// Dunkler Himmel mit Bergkämmen in mehreren Schichten.
fn backdrop(w: u32, h: u32) -> Vec<u8> {
    let ridge = |x: f32, s: f32| {
        (0..5)
            .map(|o| {
                ((x * 1.7f32.powi(o) * 3.1 + s * 7.3 + o as f32 * 1.9).sin()
                    + (x * 1.7f32.powi(o) * 5.3 + s * 3.1).sin() * 0.6)
                    * 0.5f32.powi(o)
            })
            .sum::<f32>()
            * 0.035
    };
    let aspect = w as f32 / h as f32;
    let lines: Vec<[f32; 3]> = (0..w)
        .map(|x| x as f32 / h as f32)
        .map(|x| [0.62 + ridge(x, 1.0), 0.74 + ridge(x * 1.3, 2.0), 0.88 + ridge(x * 1.8, 3.0)])
        .collect();
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = y as f32 / h as f32;
            let l = lines[x as usize];
            let glow = (-(((x as f32 / h as f32 - aspect * 0.5) / 0.9).powi(2) + ((v - 0.62) / 0.22).powi(2))).exp();
            let mut c = [0.020 + 0.05 * glow, 0.030 + 0.055 * glow, 0.052 + 0.075 * glow];
            for (i, k) in [0.75, 0.5, 0.28].iter().enumerate() {
                let t = ((v - l[i]) * h as f32 + 0.5).clamp(0.0, 1.0);
                (0..3).for_each(|j| c[j] += ([0.026, 0.034, 0.05][j] * k - c[j]) * t);
            }
            // Leichtes Korn gegen Streifen im Verlauf
            let n = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)).wrapping_mul(1274126177) >> 24) as f32
                / 255.0
                - 0.5;
            out.extend(c.map(|c| (c * 255.0 + n * 1.4 + 0.5).clamp(0.0, 255.0) as u8));
            out.push(255);
        }
    }
    out
}

/// Spielstand-Datei: im Dev-Modus im Projekt, sonst im Benutzerordner.
pub fn save_path(root: &Path, game: &str, dev: bool) -> PathBuf {
    let home = || std::env::home_dir().filter(|_| cfg!(unix)).map(|h| h.join(".local/share").into());
    match std::env::var_os("APPDATA").or_else(|| std::env::var_os("XDG_DATA_HOME")).or_else(home).filter(|_| !dev) {
        Some(d) => PathBuf::from(d).join(game).join("spielstand.json"),
        None => root.join("cache").join(format!("save-{game}.json")),
    }
}

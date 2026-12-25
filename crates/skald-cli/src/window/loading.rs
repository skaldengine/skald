//! Laden auf einem eigenen Thread, während das Fenster den Balken zeigt, danach die Übergabe an das Spiel.
use super::{
    Opts,
    screen::{Progress, Screen},
};
use crate::{
    engine::{Ahead, Engine, Loaded},
    session::Session,
};
use anyhow::Result;
use skald_core::{assets::Assets, audio::Audio, settings::Desk};
use skald_gpu::{Gpu, Swapchain};
use skald_render::LOAD;
use std::{
    sync::Arc,
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub struct Loading {
    job: Option<JoinHandle<Result<Loaded>>>,
    ready: Option<Loaded>,
    pub error: Option<String>,
    screen: Screen,
    /// Balken, 0..1
    shown: f32,
    fade: f32,
    time: f32,
    desk: Desk,
    /// So lange hat die letzte Ausgabe gedauert (s)
    pub wait: f32,
}
impl Loading {
    pub fn new(gpu: &Arc<Gpu>, a: &Assets, ahead: Ahead, o: &Opts) -> Result<Self> {
        let screen = Screen::new(a)?;
        let job = Some(start(gpu, o, || Ok(ahead)));
        Ok(Self {
            desk: a.desk.clone(),
            job,
            ready: None,
            error: None,
            screen,
            shown: 0.0,
            fade: 0.0,
            time: 0.0,
            wait: 0.0,
        })
    }
    /// Noch einmal von vorn, der Fehler ist vermutlich behoben
    pub fn retry(&mut self, gpu: &Arc<Gpu>, o: &Opts) {
        (self.error, self.shown) = (None, 0.0);
        let (root, game, scene, desk) = (o.root.clone(), o.game.clone(), o.scene.clone(), self.desk.clone());
        self.job = Some(start(gpu, o, move || {
            let mut a = Assets::open(&root, &game)?;
            // Einstellungen, die das Fenster schon gelesen hat
            a.desk = desk;
            Ahead::new(&root, &game, scene.as_deref(), Some(a))
        }));
    }
    /// Ein Bild. Rückgabe: Fenster muss neu angelegt werden. Fehler beim Laden bleiben im Dev-Modus auf dem Schirm.
    pub fn frame(&mut self, gpu: &Arc<Gpu>, swap: Option<&Swapchain>, dt: f32, dev: bool) -> Result<bool> {
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            match self.job.take().unwrap().join().unwrap_or_else(|_| Err(anyhow::anyhow!("Loading crashed"))) {
                Ok(r) => self.ready = Some(r),
                Err(e) if dev => {
                    log::error!("{e:#}");
                    self.error = Some(format!("{e:#}"));
                }
                Err(e) => return Err(e),
            }
        }
        let stage = self.advance(dt);
        let Some(swap) = swap else { return Ok(false) };
        let t = Instant::now();
        let (bar, fade, time) = (self.shown, self.fade, self.time);
        let p = Progress { bar, fade, time, stage, first: LOAD.first(), error: self.error.as_deref() };
        let stale = self.screen.draw(gpu, swap, &p)?;
        self.wait = t.elapsed().as_secs_f32().min(0.5);
        Ok(stale)
    }
    /// Balken und Blende weiterbewegen. Rückwärts läuft er nie. Rückgabe: Nummer in `skald_core::text::LOADING`
    fn advance(&mut self, dt: f32) -> usize {
        self.time += dt;
        let (stage, share) = LOAD.get();
        let ready = self.ready.is_some();
        let goal = if ready { 1.0 } else { share * 0.97 };
        // Ist alles da, wartet der Spieler nur noch auf den Balken
        let speed = if ready { 60.0 } else { 9.0 };
        self.shown = self.shown.max(self.shown + (goal - self.shown) * (1.0 - (-speed * dt).exp()));
        let step = if self.leaving() { -dt / 0.12 } else { dt / 0.5 };
        self.fade = (self.fade + step).clamp(0.0, 1.0);
        if ready { 5 } else { stage as usize }
    }
    fn leaving(&self) -> bool {
        self.ready.is_some() && self.shown > 0.985
    }
    /// Alles geladen und ausgeblendet: einmal abholen, dann beginnt das Spiel.
    pub fn done(&mut self) -> Option<Loaded> {
        if self.leaving() && self.fade <= 0.0 { self.ready.take() } else { None }
    }
}

/// Fenstergröße, für die beim Laden Texturen gewählt werden
const SIZE: [u32; 2] = [1920, 1080];
/// So lange werden vor dem ersten Bild noch Texturen verfeinert, wenn alles andere da ist
const SHARPEN: Duration = Duration::from_millis(150);

fn start(
    gpu: &Arc<Gpu>,
    o: &Opts,
    ahead: impl FnOnce() -> Result<Ahead> + Send + 'static,
) -> JoinHandle<Result<Loaded>> {
    let (gpu, root, dev) = (gpu.clone(), o.root.clone(), o.dev);
    LOAD.begin(0, 1);
    std::thread::Builder::new()
        .name("laden".into())
        .stack_size(8 << 20)
        .spawn(move || Engine::load(&gpu, &root, ahead()?.lenient(dev), SIZE, SHARPEN))
        .expect("Thread")
}
/// Aus dem Geladenen wird das laufende Spiel mit Spielstand und Ton.
pub fn begin(gpu: &Arc<Gpu>, l: Loaded, o: &Opts, size: [u32; 2]) -> Result<Session> {
    let store = o.save.as_deref().map(Session::load_store).unwrap_or_default();
    // Testspieler und Messläufe speichern nur im Speicher
    if o.save.is_some() && o.bot.is_none() {
        l.open_saves(&super::saves_dir(&o.root, &o.game, o.dev));
    }
    let mut e = Engine::new(gpu.clone(), l, size, store)?;
    e.gently();
    if !o.mute {
        let device = e.a.desk.settings.get("sound.device");
        e.audio = Audio::open(&e.a.sounds(), device.text());
        let mic = e.a.desk.settings.get("sound.microphone");
        e.audio.iter_mut().for_each(|a| a.microphone(mic.text()));
        e.sounds_on(device.text());
    }
    e.play_for_someone();
    if e.applied.auto {
        // Große Fenster beginnen mit kleinerem Anteil und arbeiten sich hoch, statt ruckelnd zu beginnen
        e.r.quality.scale = (e.r.quality.scale * (1080.0 / size[1] as f32).min(1.0)).max(0.36);
    }
    e.game.set_bot(&e.a, o.bot.as_deref())?;
    o.link.apply(&e.game)?;
    let mut s = Session::new(e);
    s.save = o.save.clone().filter(|_| o.bot.is_none());
    s.e.choose(&o.set)?;
    s.prefs = o.prefs.clone();
    Ok(s)
}

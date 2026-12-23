//! Zeichnen, während das Spiel schon den nächsten Schritt rechnet. Das lohnt sich nur, wenn der Prozessor die Bildrate
//! bestimmt: Dann dauert ein Bild so lange wie das Längere von beidem statt so lange wie beides zusammen. Sonst liefe
//! die Eingabe nur länger, siehe `Session::share_out`.
use super::Engine;
use anyhow::Result;
use skald_gpu::Swapchain;
use skald_render::{Overlay, View};
use skald_work::{Clock, Part};
use std::{
    sync::{Arc, Mutex, atomic::Ordering},
    time::Instant,
};

/// Was aus dem letzten Bild wurde
struct Drawn {
    result: Result<bool>,
    parts: Vec<Part>,
    /// Warten auf Karte und Bildschirm (ms)
    waited: f32,
}
#[derive(Default)]
pub struct Aside {
    /// Dieses Bild nebenher zeichnen, in dieses Fenster. Gilt für ein Bild
    pub window: Option<Arc<Swapchain>>,
    drawn: Arc<Mutex<Option<Drawn>>>,
    /// Das letzte nebenher gezeichnete Bild: seine Abschnitte, seine Arbeit, sein Warten auf die Karte und wie lange
    /// das Spiel darauf wartete (ms)
    pub parts: Vec<Part>,
    pub spent: [f32; 3],
    stale: bool,
    /// Wann die Eingabe dieses Bildes gelesen wurde
    pub since: Option<Instant>,
    /// Erfährt nach jedem Abschicken, wann dessen Eingabe gelesen wurde
    pub sent: Option<Arc<dyn Fn(Instant) + Send + Sync>>,
}
impl Aside {
    fn take(&self) -> Option<Drawn> {
        self.drawn.lock().unwrap_or_else(|e| e.into_inner()).take()
    }
}
impl Engine {
    /// Auf das Bild warten, das nebenher entstand
    pub fn collect(&mut self) -> Result<()> {
        let t = Instant::now();
        self.r.wait();
        let Some(d) = self.aside.take() else { return Ok(()) };
        let all = d.parts.first().map_or(0.0, |p| p.ms);
        self.aside.spent = [(all - d.waited).max(0.0), d.waited, t.elapsed().as_secs_f32() * 1000.0];
        self.aside.parts = d.parts;
        self.snapped();
        self.aside.stale |= d.result?;
        Ok(())
    }
    /// Alles, was in das Fenster zeichnet, zurückholen, bevor jemand seine Bilder ersetzt
    pub fn let_go(&mut self) -> Result<()> {
        self.collect()?;
        self.aside.window = None;
        Ok(())
    }
    /// Muss das Fenster nach dem Bild davor neu angelegt werden?
    pub(super) fn stale(&mut self) -> bool {
        std::mem::take(&mut self.aside.stale)
    }
    /// Zeichnen, hier oder nebenher
    pub(super) fn render(&mut self, v: View, swap: Option<&Swapchain>, top: Option<&mut dyn Overlay>) -> Result<bool> {
        let (size, since, sent) = (self.size, self.aside.since.take(), self.aside.sent.clone());
        let tell = move || {
            if let (Some(f), Some(t)) = (sent, since) {
                f(t);
            }
        };
        let window = self.aside.window.take().filter(|_| top.is_none());
        let Some(window) = window else {
            self.aside.parts.clear();
            self.aside.spent = [0.0; 3];
            let r = self.r.render_with(&v, size, swap, top);
            tell();
            self.snapped();
            return r;
        };
        let (out, gpu) = (self.aside.drawn.clone(), self.gpu.clone());
        self.r.lend(move |r| {
            skald_work::begin_as("picture", Clock::Wall);
            let result = r.render_with(&v, size, Some(&window), None);
            tell();
            // Auch das Aufräumen gehört hierher, die Liste der Dinge ist groß
            drop((v, window));
            let waited = gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
            let d = Drawn { result, parts: skald_work::end(), waited };
            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
        });
        Ok(false)
    }
}

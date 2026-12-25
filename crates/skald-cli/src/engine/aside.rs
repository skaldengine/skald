//! Zeichnen, während das Spiel schon den nächsten Schritt rechnet. Das lohnt sich nur, wenn der Prozessor die Bildrate
//! bestimmt: Dann dauert ein Bild so lange wie das Längere von beidem statt so lange wie beides zusammen. Sonst liefe
//! die Eingabe nur länger, siehe `Session::share_out`.
use super::Engine;
use anyhow::Result;
use skald_gpu::Swapchain;
use skald_render::{Camera, FlatView, Overlay, Renderer, View};
use skald_work::{Clock, Part};
use std::{
    sync::{Arc, Mutex, atomic::Ordering},
    time::{Duration, Instant},
};

/// Was aus dem letzten Bild wurde
struct Drawn {
    result: Result<bool>,
    parts: Vec<Part>,
    /// Warten auf Karte und Bildschirm (ms)
    waited: f32,
    /// Ansicht und Bilder einer 2D-Szene
    flat: Shown,
    /// Wann die Karte dieses Bild anfing, wenn es vor ihr Schlange stand
    turn: Option<Instant>,
}
pub type Shown = Option<(Camera, Box<FlatView>)>;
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
    /// Wann das Bild begann, das gerade nebenher entsteht
    begun: Option<Instant>,
    /// So lange dauert eines, geglättet (ms)
    usual: f32,
    /// Davon Arbeit, ohne das Warten auf die Karte, eher zu viel als zu wenig (ms)
    work: f32,
    turn: Option<Instant>,
    napped: [bool; 2],
    /// Wann die Eingabe dieses Bildes gelesen wurde
    pub since: Option<Instant>,
    /// Erfährt nach jedem Abschicken, wann dessen Eingabe gelesen wurde
    pub sent: Option<Arc<dyn Fn(Instant) + Send + Sync>>,
}
/// Lieber etwas zu früh fertig: Wer zu lange wartet, verliert Bilder (ms)
const SPARE: f32 = 0.7;

impl Aside {
    /// So lange darf der nächste Schritt noch warten. Was in dieser Zeit gedrückt wird, gehört noch dazu. `lead`: So lange
    /// dauern ein Schritt und danach das Sammeln für das Bild, `gpu`: so lange rechnet die Karte an einem (ms)
    pub fn slack(&self, lead: [f32; 2], gpu: f32) -> Duration {
        let since = |t: Instant| t.elapsed().as_secs_f32() * 1000.0;
        let left = match (self.turn, self.begun) {
            (Some(t), _) => before_card(since(t), gpu, lead[0] + lead[1], self.work),
            (_, Some(t)) => self.usual - since(t) - lead[0] * 1.1 - SPARE,
            _ => 0.0,
        };
        Duration::from_secs_f32(left.clamp(0.0, 50.0) / 1000.0)
    }
    pub fn began_too_late(&mut self, napped: bool) -> bool {
        let before = self.napped[1];
        self.napped = [napped && self.turn.is_some(), self.napped[0]];
        before && self.turn.is_none()
    }
    fn take(&self) -> Option<Drawn> {
        self.drawn.lock().unwrap_or_else(|e| e.into_inner()).take()
    }
}
/// Die Karte ist der Engpass: Sie fing vor `gone` ms das vorletzte Bild an und rechnet an jedem `gpu` ms. Das nächste
/// soll abgeschickt sein, kurz bevor sie mit dem letzten fertig ist, sonst steht es Schlange und wird nur älter
fn before_card(gone: f32, gpu: f32, lead: f32, work: f32) -> f32 {
    2.0 * gpu - gone - lead * 1.1 - work - skald_gpu::SPARE.as_secs_f32() * 1000.0
}
/// Ansichten desselben Augenblicks und wo sie auf dem Bildschirm liegen
struct Shots {
    views: Vec<View>,
    rects: Vec<[f32; 4]>,
}
/// Zeichnen. Nach einem Schnitt fehlt Geometrie: Einzelbilder fangen noch einmal an, sobald sie da ist
fn drawn(
    r: &mut Renderer,
    s: &mut Shots,
    size: [u32; 2],
    swap: Option<&Swapchain>,
    mut top: Option<&mut dyn Overlay>,
) -> Result<bool> {
    let mut once = |r: &mut Renderer, s: &mut Shots| match &mut s.views[..] {
        [v] => r.render_with(v, size, swap, again(&mut top)),
        all => r.render_split(all, &s.rects, size, swap, again(&mut top)),
    };
    let mut out = once(r, s);
    for _ in 0..8 {
        if out.is_err() || !s.views.iter().any(|v| v.cut) || !r.filled {
            break;
        }
        s.views.iter_mut().for_each(|v| v.stamps.clear());
        r.once_more();
        out = once(r, s);
    }
    out
}
fn again<'a>(top: &'a mut Option<&mut dyn Overlay>) -> Option<&'a mut dyn Overlay> {
    top.as_mut().map(|t| &mut **t as &mut dyn Overlay)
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
        // Kürzer wird es sofort, länger nur langsam: So wartet niemand auf einen Ausreißer
        let k = if all < self.aside.usual { 0.5 } else { 0.1 };
        self.aside.usual += (all - self.aside.usual) * k;
        self.aside.work = (all - d.waited).max(self.aside.work * 0.95);
        (self.aside.begun, self.aside.turn) = (None, d.turn);
        self.flat = d.flat;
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
    /// Zeichnen, hier oder nebenher. Mehr als eine Ansicht: ein geteilter Bildschirm
    pub(super) fn render(
        &mut self,
        views: Vec<View>,
        swap: Option<&Swapchain>,
        top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        let (size, since, sent) = (self.size, self.aside.since.take(), self.aside.sent.clone());
        let tell = move || {
            if let (Some(f), Some(t)) = (sent, since) {
                f(t);
            }
        };
        let (spare, rects) = {
            let w = self.game.world.borrow();
            // Der Editor und freie Ansichten zeigen nur eine
            let all = w.panes.rects();
            (w.spare.clone(), if views.len() == all.len() { all } else { w.panes.layout.rects(views.len()) })
        };
        let mut s = Shots { views, rects };
        let window = self.aside.window.take().filter(|_| top.is_none());
        let Some(window) = window else {
            self.aside.parts.clear();
            self.aside.spent = [0.0; 3];
            let r = drawn(&mut self.r, &mut s, size, swap, top);
            let v = &mut s.views[0];
            self.flat = v.flat.take().map(|f| (v.cam, f));
            spare.give(std::mem::take(&mut v.instances));
            tell();
            self.snapped();
            return r;
        };
        self.aside.begun = Some(Instant::now());
        let (out, gpu) = (self.aside.drawn.clone(), self.gpu.clone());
        self.r.lend(move |r| {
            skald_work::begin_as("picture", Clock::Wall);
            let result = drawn(r, &mut s, size, Some(&window), None);
            tell();
            // Auch das Aufräumen gehört hierher
            let v = &mut s.views[0];
            spare.give(std::mem::take(&mut v.instances));
            let flat = v.flat.take().map(|f| (v.cam, f));
            drop((s, window));
            let waited = gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
            let parts = skald_work::end();
            // Das nächste Bild müsste ohnehin so lange warten, hier erfährt man nebenbei, wann die Karte so weit ist
            let turn = gpu.turn().ok().flatten();
            let d = Drawn { result, parts, waited, flat, turn };
            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
        });
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Karte 13 ms, Schritt 5, Bild 8: Ausgeruht abgeschickt, wartet das Bild nur noch die Reserve lang
    #[test]
    fn a_picture_arrives_just_before_the_card_is_free() {
        let (gpu, lead, work) = (13.0, 5.0, 8.0);
        let wait = before_card(0.0, gpu, lead, work);
        let sent = wait + lead + work;
        assert!((1.5..2.1).contains(&(2.0 * gpu - sent)), "{sent}");
        // Wer schon zu spät ist, wartet gar nicht
        assert!(before_card(14.0, gpu, lead, work) < 0.0);
        assert!(Aside::default().slack([5.0, 1.0], 13.0).is_zero());
    }
    #[test]
    fn a_nap_is_blamed_two_pictures_later() {
        let mut a = Aside { turn: Some(Instant::now()), ..Aside::default() };
        assert!(!a.began_too_late(true) && !a.began_too_late(false));
        a.turn = None;
        assert!(a.began_too_late(true));
        assert!((0..3).all(|_| !a.began_too_late(true)));
    }
}

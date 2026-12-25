//! Den jetzigen Moment zeichnen und aufnehmen, auf Wunsch mit einer anderen Kamera.
use super::{Engine, Img, beside::Beside, detail::Gaze, land, marks};
use anyhow::Result;
use glam::Vec3;
use skald_core::ui::Text;
use skald_gpu::Swapchain;
use skald_render::{Camera, FLOWS, I_HELD, I_UNSEEN, Overlay, View};
use skald_work::part;
use std::time::Duration;

/// Andere Ansicht für eine Aufnahme, ohne die Kamera des Spiels anzufassen.
#[derive(Clone, Copy, Default, Debug)]
pub struct Eye {
    pub pos: Option<Vec3>,
    pub target: Option<Vec3>,
    pub fov: Option<f32>,
    pub debug: u32,
}
impl Eye {
    pub fn free(&self) -> bool {
        self.pos.is_some() || self.target.is_some() || self.fov.is_some()
    }
    fn turn(&self, c: &mut Camera) {
        c.pos = self.pos.unwrap_or(c.pos);
        c.target = self.target.unwrap_or(c.target);
        c.fov = self.fov.unwrap_or(c.fov);
    }
}

/// Für ein weiteres Bild noch einmal ausleihen
impl Engine {
    /// Zonen dorthin holen, wohin eine freie Ansicht blickt, auch wenn das Spiel gerade woanders spielt.
    fn visit(&mut self, eye: &Eye) -> Result<()> {
        let old = self.game.world.borrow().seen_from;
        if eye.pos == old {
            return Ok(());
        }
        {
            let mut w = self.game.world.borrow_mut();
            w.seen_from = eye.pos;
            w.tend_zones(&self.a, false)?;
        }
        self.follow_needs();
        Ok(())
    }
    /// Aktuellen Moment zeichnen. Rückgabe: Fenster muss neu angelegt werden.
    pub fn draw(&mut self, swap: Option<&Swapchain>, eye: &Eye) -> Result<bool> {
        self.draw_with(swap, eye, None)
    }
    /// Dasselbe, `top` darf die Ansicht noch ändern und zeichnet danach weiter.
    pub fn draw_with(&mut self, swap: Option<&Swapchain>, eye: &Eye, top: Option<&mut dyn Overlay>) -> Result<bool> {
        self.collect()?;
        let old = self.stale();
        if let Some(begin) = self.waiting {
            return Ok(self.draw_waiting(begin, swap, top)? || old);
        }
        self.visit(eye)?;
        Ok(self.paint(swap, eye, top, None)? || old)
    }
    pub(super) fn paint(
        &mut self,
        swap: Option<&Swapchain>,
        eye: &Eye,
        mut top: Option<&mut dyn Overlay>,
        beside: Option<&Beside>,
    ) -> Result<bool> {
        let (main, single) = (beside.is_none(), eye.free() || beside.is_some());
        let other = self.second.follows.take().filter(|_| main);
        self.r.set_follows(other.is_some());
        let q = &self.r.quality;
        {
            let desk = &mut self.game.world.borrow_mut().desk;
            (desk.fewer, desk.crowd) = ([1.0 - q.plants, 1.0 - q.particles], q.crowd);
            desk.flows = q.smoke.of(FLOWS);
        }
        let mut cam = {
            let mut w = self.game.world.borrow_mut();
            w.reel_in();
            w.cam
        };
        eye.turn(&mut cam);
        let seen = self.r.contrast.filter(|_| !self.r.quality.reference);
        if main {
            self.game.world.borrow_mut().step_keys(&cam, seen);
        }
        let w = self.game.world.borrow();
        let g = Gaze::new(&cam, self.size[1], self.r.quality.textures).all(&w).and(other);
        self.r.live = self.gentle && !std::mem::take(&mut self.fresh);
        if beside.is_none_or(|b| !b.same) {
            part!("streaming");
            if self.gentle {
                self.stock.frame(&mut self.r, &w, &g)?;
            } else {
                // Einzelbilder warten auf jede Textur, damit sie immer gleich aussehen
                self.stock.fill(&mut self.r, &w, &g, Duration::MAX)?;
            }
        }
        let mut v = {
            part!("view");
            self.slots.update(&w, &mut self.r)?;
            land::follow(&mut self.land, &self.gpu, &mut self.r, &w, self.gentle)?;
            w.view(&self.r.res.mesh_ids, &self.slots.map)
        };
        eye.turn(&mut v.cam);
        if eye.free() {
            v.cam.aperture = 0.0;
            (v.cam.see_through, v.cam.see_plants) = (0.0, 0.0);
            // Freie Ansichten zeigen die Szene auch, wenn das Spiel gerade abgeblendet hat
            v.fade = 1.0;
            v.cam.roll = 0.0;
            // Von außen gesehen hat die Figur einen Körper und nichts vor dem Auge
            v.instances.retain(|i| i.flags & I_HELD == 0);
            v.instances.iter_mut().for_each(|i| i.flags &= !I_UNSEEN);
            w.ui.hand_over(&mut v, [0.0, 0.0, w.ui.width, 1080.0], 0);
        }
        v.cards = w.cards(&v.cam);
        let part = if single { self.size } else { w.pane_size(0, self.size) };
        v.flat = w.flat_view(single.then_some(&v.cam), 1.0, part);
        v.debug = eye.debug;
        if eye.debug == marks::VIEW {
            v.debug = 0;
            marks::draw(&w, &mut v, self.size);
        }
        drop(w);
        let more = if single { vec![] } else { self.other_views(&v) };
        {
            let mut w = self.game.world.borrow_mut();
            w.reel_out();
            w.await_zones(self.stock.short);
        }
        let n = self.backlog.len().min(512);
        if other.is_some() {
            v.stamps.extend_from_slice(&self.backlog[..n]);
        } else {
            v.stamps.extend(self.backlog.drain(..n));
        }
        let mut views = vec![v];
        views.extend(more);
        for k in 1..views.len() {
            views[k].stamps = views[0].stamps.clone();
        }
        if let Some(l) = self.land.as_mut().filter(|_| views[0].flat.is_none()) {
            l.show(&mut self.r, &self.game.world.borrow(), &mut views, self.gentle)?;
        }
        if let Some(t) = &mut top {
            let own = (views[0].cam.pos, views[0].cam.target);
            t.view(&mut views[0]);
            if (views[0].cam.pos, views[0].cam.target) != own {
                // Der Editor sieht sich selbst um, und Bilder in 3D drehen sich zu ihm
                views.truncate(1);
                views[0].cards = self.game.world.borrow().cards(&views[0].cam);
            }
        }
        // Bild für einen Spielstand: entsteht nebenher, sobald wieder die Ansicht des Spiels zu sehen ist
        if !single && let Some(slot) = self.game.world.borrow_mut().snap.take() {
            self.snapping = Some(slot);
            self.r.snap();
        }
        part!("render");
        self.render(views, swap, top)
    }
    /// Das fertige Bild für einen Spielstand abholen
    pub(super) fn snapped(&mut self) {
        if self.snapping.is_some()
            && let Some(px) = self.r.snapped()
            && let Some(slot) = self.snapping.take()
        {
            self.a.saves.set_picture(&slot, skald_render::SNAP, px);
        }
    }
    /// Geteilter Bildschirm: was die anderen Kameras sehen. `first` ist die Ansicht der ersten
    fn other_views(&self, first: &View) -> Vec<View> {
        let mut w = self.game.world.borrow_mut();
        let count = w.panes.count();
        let one = |k| {
            w.look_through(k);
            let mut v = match w.is_flat() {
                // Alles Übrige gibt es nur in 3D, und Anzeigen zeichnet die erste Ansicht für alle
                true => View { flat: w.flat_view(None, 1.0, w.pane_size(k, self.size)), ..flat_like(first, w.cam) },
                false => w.view(&self.r.res.mesh_ids, &self.slots.map),
            };
            v.cards = w.cards(&v.cam);
            w.look_through(k);
            (v.debug, v.cut) = (first.debug, v.cut || first.cut);
            v
        };
        (1..count).map(one).collect()
    }
    /// Denselben Moment mehrfach zeichnen, bis Licht und Kanten ruhig sind.
    pub fn settle(&mut self, eye: &Eye, frames: u32, cut: bool) -> Result<Img> {
        self.note_moving();
        let old = self.game.world.borrow().cut;
        if cut {
            // Immer dieselben Zufallszahlen: Zwei Aufnahmen desselben Moments sind gleich, egal was davor war
            self.r.steady();
        }
        for i in 0..frames.max(1) {
            self.game.world.borrow_mut().cut_all(cut && i == 0);
            self.draw(None, eye)?;
            // Nur beim ersten Mal bewegt: danach steht die Szene
            for s in &mut self.r.res.skinned {
                s.prev.clone_from(&s.bones);
            }
            let mut w = self.game.world.borrow_mut();
            w.stamps.clear();
            w.remember();
        }
        self.game.world.borrow_mut().cut = old;
        self.capture()
    }
    /// Danach steht alles: Wer sich bewegt hat, muss man sich vorher merken
    fn note_moving(&mut self) {
        let w = self.game.world.borrow();
        if w.time != self.moving.0 || w.time == 0.0 {
            let (time, on) = (w.time, self.in_motion().collect());
            drop(w);
            self.moving = (time, on);
        }
    }
    /// Dinge, die im letzten Schritt des Spiels nicht stillstanden
    pub fn in_motion(&self) -> impl Iterator<Item = u32> + use<> {
        let w = self.game.world.borrow();
        let on =
            w.entities.iter().filter(|e| e.char.is_none() && e.held.is_none() && !e.prev.abs_diff_eq(e.xform(), 1e-6));
        on.map(|e| e.id).collect::<Vec<_>>().into_iter()
    }
    pub fn capture(&self) -> Result<Img> {
        self.gpu.wait_submitted()?;
        let (w, h, px) = self.r.capture()?;
        Ok(Img { w, h, px })
    }
    /// Beschriftung unten links ins nächste Bild.
    pub fn label(&self, t: &str) {
        let mut w = self.game.world.borrow_mut();
        let k = w.ui.font.width(t, 34.0, 1.0);
        w.ui.rect(20.0, 1000.0, k + 40.0, 60.0, [0.0, 0.0, 0.0, 0.7], 10.0, 0.0);
        w.ui.text(40.0, 1043.0, t, Text { size: 34.0, spacing: 1.0, ..Default::default() });
    }
}
/// Dieselbe Zeit und Blende für ein weiteres Bild einer 2D-Szene
fn flat_like(v: &View, cam: Camera) -> View {
    View { cam, time: v.time, dt: v.dt, fade: v.fade, backdrop: v.backdrop, ..Default::default() }
}

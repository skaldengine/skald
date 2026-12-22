//! Szenenwechsel: mit Schnitt und kurzem Warten, oder nahtlos in eine Szene, die schon bereitliegt.
use super::{Engine, detail::Gaze};
use anyhow::Result;
use skald_gpu::Swapchain;
use skald_render::View;
use std::time::{Duration, Instant};

impl Engine {
    /// Hat die Szene gewechselt, alles nachziehen, was auf der Karte liegt. Angekündigtes schon einmal holen.
    pub(super) fn follow_scene(&mut self) -> Result<()> {
        if let Some(n) = self.game.upcoming() {
            self.stock.announce(n);
        }
        let (now, moved) = {
            let mut w = self.game.world.borrow_mut();
            (w.scene_name.clone(), w.moved.take())
        };
        if now == self.scene && moved.is_none() {
            return Ok(());
        }
        self.scene = now;
        self.stock.enter(self.a.needs(Some(&self.scene))?);
        self.waiting = Some(Instant::now());
        match &moved {
            Some(m) => {
                self.r.shift(m.shift);
                self.slots.rename(&m.ids, &self.r);
                self.stock.fill_missing(&mut self.r)?;
                self.waiting = None;
            }
            None => {
                self.slots.clear(&self.r);
                self.r.restart();
                self.stock.calm(false);
                if !self.gentle {
                    self.wait(Duration::MAX)?;
                }
            }
        }
        Ok(())
    }
    /// Nachschub für die neue Szene holen, höchstens so lange. Ist alles da, beginnt sie mit einem Schnitt.
    pub(super) fn wait(&mut self, limit: Duration) -> Result<()> {
        let Some(begin) = self.waiting else { return Ok(()) };
        let done = {
            let w = self.game.world.borrow();
            let g = Gaze::new(&w.cam, self.size[1]);
            self.stock.fill(&mut self.r, &w, &g, limit)?
        };
        if !done {
            return Ok(());
        }
        self.waiting = None;
        self.stock.calm(self.gentle);
        self.game.world.borrow_mut().cut = true;
        self.r.trail_fresh = true;
        self.report(&format!("Scene '{}' loaded after {:.1} s", self.scene, begin.elapsed().as_secs_f32()));
        Ok(())
    }
    fn report(&self, what: &str) {
        let (used, total) = self.gpu.memory();
        log::info!("{what}, graphics memory {} of {} MB", used >> 20, total >> 20);
    }
    /// Schwarzbild mit einem schmalen Balken, die alte Szene gibt es nicht mehr
    pub(super) fn draw_waiting(&mut self, begin: Instant, swap: Option<&Swapchain>) -> Result<bool> {
        let mut w = self.game.world.borrow_mut();
        let (k, x) = (self.stock.share(&self.r), w.ui.width / 2.0 - 160.0);
        let show = (begin.elapsed().as_secs_f32() - 0.6).clamp(0.0, 1.0);
        let old = std::mem::take(&mut w.ui.items);
        w.ui.rect(x, 1000.0, 320.0, 2.0, [0.5, 0.5, 0.5, 0.25 * show], 1.0, 0.0);
        w.ui.rect(x, 1000.0, (320.0 * k).max(2.0), 2.0, [0.93, 0.85, 0.7, 0.9 * show], 1.0, 0.0);
        let v = View {
            fade: 0.0,
            cut: true,
            dt: 1.0 / 60.0,
            ui: std::mem::replace(&mut w.ui.items, old),
            ..Default::default()
        };
        self.r.render(&v, self.size, swap)
    }
}

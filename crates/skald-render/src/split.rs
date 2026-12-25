//! Geteilter Bildschirm: mehrere Kameras auf dieselbe Welt, jede mit eigenem Gedächtnis (Verläufe, Belichtung, Nebel),
//! alle mit denselben Netzen, Texturen und Figuren. Ohne Teilung liegt hier nichts.
mod aside;

pub(crate) use aside::Aside;

use crate::{
    Overlay, Part, Renderer, View,
    fields::Near,
    frame::{Inner, Last, Targets},
    sides::Solid,
};
use anyhow::{Context, Result, ensure};
use skald_gpu::{Gpu, Image, ImageDesc, Swapchain, vk};
use std::{
    mem::{swap, take},
    thread::JoinHandle,
};

/// Was eine Kamera von Bild zu Bild behält
pub struct Pane {
    passes: Solid,
    near: Near,
    t: Option<Targets>,
    coming: Option<JoinHandle<Result<Inner>>>,
    last: Last,
    reset_next: u32,
    trail_fresh: bool,
}
impl Default for Pane {
    fn default() -> Self {
        Self {
            passes: Solid::default(),
            near: Near::default(),
            t: None,
            coming: None,
            last: Last::default(),
            reset_next: 1,
            trail_fresh: true,
        }
    }
}
impl Pane {
    fn let_go(&mut self, gpu: &Gpu) {
        if let Some(Ok(Ok(new))) = self.coming.take().map(JoinHandle::join) {
            new.free(gpu);
        }
        self.t.take().into_iter().for_each(|t| t.free(gpu));
        // Bis sie wieder gebraucht wird, brennen andere Feuer
        if self.passes.is_there() {
            self.passes.rays.iter_mut().for_each(|r| r.indirect.rest(gpu));
        }
        (self.reset_next, self.trail_fresh) = (1, true);
    }
}
#[derive(Default)]
pub struct Split {
    /// Ab der zweiten Kamera
    panes: Vec<Pane>,
    /// Alle Bilder zusammen
    pub whole: Option<Image>,
}

impl Renderer {
    pub(crate) fn is_split(&self) -> bool {
        self.split.whole.is_some()
    }
    /// Mehrere Ansichten desselben Augenblicks in ein Bild. `rects`: x, y, Breite, Höhe je Ansicht als Anteil am Ganzen.
    /// Eine negative Breite ist ein Spiegel: Das Bild liegt seitenverkehrt an derselben Stelle, über denen davor
    pub fn render_split(
        &mut self,
        views: &mut [View],
        rects: &[[f32; 4]],
        out: [u32; 2],
        swap: Option<&Swapchain>,
        mut top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        ensure!(views.len() == rects.len() && views.len() > 1, "a split screen needs one rectangle for each view");
        if views.iter().all(|v| v.flat.is_some()) {
            self.whole_again();
            let parts: Vec<Part> = rects.iter().map(|r| Part::new(*r, out, false)).collect();
            return self.render_flat(views, &parts, out, swap, top);
        }
        self.ready_3d()?;
        self.hdr = swap.and_then(|s| s.hdr);
        self.prepare_panes(views.len(), out)?;
        let (n, most) = (self.n, views.len() - 1);
        for (k, v) in views.iter_mut().enumerate() {
            let p = Part::new(rects[k], out, k < most);
            v.part = Some(p);
            self.exchange(k);
            let cmd = self.compose(v, p.size, swap.is_some(), false);
            let sent = cmd.and_then(|cmd| {
                let ldr = &self.t.as_ref().context("there are no render targets")?.full.ldr;
                let whole = self.split.whole.as_ref().context("there is no picture to join the views in")?;
                cmd.blit_to(ldr, whole, p.at, p.size, p.flip);
                if k < most { self.gpu.submit(cmd, None).map(|_| None) } else { Ok(Some(cmd)) }
            });
            self.exchange(k);
            if let Some(mut cmd) = sent? {
                if let Some(t) = &mut top {
                    t.draw(&mut cmd, self.picture().context("there are no render targets")?)?;
                }
                self.n = n + 1;
                let stale = self.present(cmd, swap, top.as_deref())?;
                self.complete(views.len())?;
                return Ok(stale);
            }
        }
        Ok(false)
    }
    /// Das Gedächtnis der Kamera `k` einsetzen. Noch einmal gerufen kommt alles zurück
    pub(crate) fn exchange(&mut self, k: usize) {
        let mut panes = take(&mut self.split.panes);
        if let Some(p) = k.checked_sub(1).and_then(|k| panes.get_mut(k)) {
            self.trade(p);
        }
        self.split.panes = panes;
    }
    fn trade(&mut self, p: &mut Pane) {
        swap(&mut self.passes, &mut p.passes);
        swap(&mut self.fields.near, &mut p.near);
        swap(&mut self.t, &mut p.t);
        swap(&mut self.coming, &mut p.coming);
        swap(&mut self.last, &mut p.last);
        swap(&mut self.reset_next, &mut p.reset_next);
        swap(&mut self.trail_fresh, &mut p.trail_fresh);
    }
    /// Für jede Kamera, auch die erste
    pub(crate) fn each_pane(&mut self, mut f: impl FnMut(&mut Self)) {
        for k in 0..=self.split.panes.len() {
            self.exchange(k);
            f(self);
            self.exchange(k);
        }
        self.each_aside(&mut f);
    }
    fn prepare_panes(&mut self, count: usize, out: [u32; 2]) -> Result<()> {
        while self.split.panes.len() + 1 < count {
            let passes = self.one_more()?;
            self.split.panes.push(Pane { passes, ..Pane::default() });
        }
        self.rest(count - 1);
        let wide = self.hdr.is_some();
        let format = if wide { vk::Format::R16G16B16A16_SFLOAT } else { vk::Format::R8G8B8A8_UNORM };
        if self.split.whole.as_ref().is_none_or(|w| [w.w(), w.h()] != out || w.format != format) {
            self.gpu.wait_idle();
            self.split.whole.take().into_iter().for_each(|i| self.gpu.destroy_image(i));
            let d = ImageDesc::d2("split screen", format, out[0], out[1]).storage().color();
            self.split.whole = Some(self.gpu.image(&d)?);
        }
        Ok(())
    }
    /// Kameras ab `keep` ruhen: Ihre Bilder werden frei, die Schritte bleiben für das nächste Mal
    fn rest(&mut self, keep: usize) {
        if self.split.panes.iter().skip(keep).all(|p| p.t.is_none()) {
            return;
        }
        self.gpu.wait_idle();
        for p in self.split.panes.iter_mut().skip(keep) {
            p.let_go(&self.gpu);
        }
    }
    /// Wieder eine Kamera für den ganzen Bildschirm
    pub(crate) fn whole_again(&mut self) {
        if let Some(w) = self.split.whole.take() {
            self.rest(0);
            self.gpu.wait_idle();
            self.gpu.destroy_image(w);
        }
    }
}
impl Part {
    /// Rechteck in Bildpunkten. Nachbarn teilen sich eine Kante, auch wenn die Größe nicht aufgeht
    pub fn new(r: [f32; 4], out: [u32; 2], more: bool) -> Self {
        let at = |v: f32, i: usize| (v * out[i] as f32).round() as u32;
        let (x, y) = (at(r[0], 0), at(r[1], 1));
        let size = [(at(r[0] + r[2].abs(), 0) - x).max(16), (at(r[1] + r[3], 1) - y).max(16)];
        Self { at: [x, y], size, whole: out, more, flip: r[2] < 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neighbours_share_an_edge() {
        let out = [1367, 769];
        let (a, b) = (Part::new([0.0, 0.0, 0.5, 1.0], out, true), Part::new([0.5, 0.0, 0.5, 1.0], out, false));
        assert_eq!((a.at[0] + a.size[0], b.at[0] + b.size[0], a.size[1]), (b.at[0], 1367, 769));
        let m = Part::new([0.5, 0.0, -0.5, 1.0], out, false);
        assert_eq!((m.at, m.size, m.flip, b.flip), (b.at, b.size, true, false));
    }
}

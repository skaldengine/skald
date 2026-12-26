mod finish;
mod glow;
mod light;
mod paint;
mod pictures;
mod targets;
#[cfg(test)]
mod tests;
mod ui;

use super::{data, on_grid, targets::Want};
use crate::{FlatView, Look, Part, View};
use anyhow::{Context, Result, ensure};
use skald_wgpu::{Card, Frame, Image, Shaders, raw, wgpu::TextureUsages};
use targets::Targets;

struct Ctx<'a> {
    v: &'a View,
    w: &'a FlatView,
    t: &'a Targets,
    look: &'a Look,
    f: u64,
}

pub struct Drawing {
    light: light::Light,
    glow: glow::Glow,
    paint: paint::Paint,
    finish: finish::Finish,
    ui: ui::Ui,
    art: pictures::Gallery,
    font: Image,
    t: Vec<Targets>,
    whole: Option<Image>,
    shown: Option<Image>,
    n: u64,
}
impl Drawing {
    pub fn new(card: &Card, shaders: &Shaders, font: Image) -> Result<Self> {
        Ok(Self {
            light: light::Light::new(card, shaders)?,
            glow: glow::Glow::new(card, shaders)?,
            paint: paint::Paint::new(card, shaders)?,
            finish: finish::Finish::new(card, shaders)?,
            ui: ui::Ui::new(card, shaders)?,
            art: Default::default(),
            font,
            t: vec![],
            whole: None,
            shown: None,
            n: 0,
        })
    }
    pub fn draw(
        &mut self,
        f: &mut Frame,
        (views, parts): (&[View], &[Part]),
        out: [u32; 2],
        look: &Look,
    ) -> Result<Image> {
        self.n += 1;
        self.t.truncate(views.len());
        if views.len() > 1 {
            renew(f.card, &mut self.whole, "split screen", out);
        } else {
            self.whole = None;
        }
        for (k, v) in views.iter().enumerate() {
            let Some(w) = &v.flat else { continue };
            self.scene(f, k, (v, w), parts.get(k).map_or(out, |p| p.size), look);
            if let (Some(p), Some(whole)) = (parts.get(k), &self.whole) {
                ensure!(!p.flip, "A view that stands on its head cannot be drawn in a browser yet.");
                f.copy(&self.t[k].ldr, whole, p.at);
            }
        }
        let first = self.t.first().map(|t| &t.ldr);
        let on = self.whole.as_ref().or(first).context("There is no 2D scene to draw.")?.clone();
        self.ui.over(f, &views[0], &self.font, &on);
        if !self.finish.shows_apart(look) {
            return Ok(on);
        }
        renew(f.card, &mut self.shown, "shown", on.size);
        let shown = self.shown.clone().context("There is no picture to show.")?;
        self.finish.display(f, look, &on, &shown);
        Ok(shown)
    }
    fn scene(&mut self, f: &mut Frame, k: usize, (v, w): (&View, &FlatView), out: [u32; 2], look: &Look) {
        let want = Want::new(w, out, false);
        match self.t.get_mut(k) {
            Some(t) if t.want == want => {}
            Some(t) => *t = Targets::new(f.card, want),
            None => self.t.push(Targets::new(f.card, want)),
        }
        if paint::needs_behind(w) {
            self.t[k].need_behind(f.card);
        }
        let pages = self.art.fetch(f.card, &w.art, self.n);
        let t = &self.t[k];
        let whole = data(v, w, t.want.size, t.cells.size);
        let x = Ctx { v, w, t, look, f: f.data(&[whole]) };
        let lists = paint::Lists::new(f, w, pages);
        if w.lit {
            self.light.record(f, &x);
            if w.bounce > 0.0 {
                let x = Ctx { f: f.data(&[on_grid(whole, w)]), ..x };
                self.glow.record(f, &x, &self.paint, &lists);
            }
        }
        self.paint.record(f, &x, &lists);
        self.finish.record(f, &x);
    }
}

fn renew(card: &Card, image: &mut Option<Image>, name: &str, size: [u32; 2]) {
    if image.as_ref().is_none_or(|i| i.size != size) {
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::STORAGE_BINDING;
        *image = Some(card.image(name, raw(skald_draw::Format::Rgba8), size, 1, usage));
    }
}

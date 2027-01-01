use super::{Engine, Img, beside::Beside, detail::Gaze, land, marks};
use anyhow::Result;
use glam::Vec3;
use skald_core::ui::Text;
use skald_gpu::Swapchain;
use skald_render::{Camera, FLOWS, I_HELD, I_SHEER, I_UNSEEN, Overlay, Still, View};
use skald_work::{Steps, part};
use std::time::Duration;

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
    pub fn turn(&self, c: &mut Camera) {
        c.pos = self.pos.unwrap_or(c.pos);
        c.target = self.target.unwrap_or(c.target);
        c.fov = self.fov.unwrap_or(c.fov);
    }
}

impl Engine {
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
    pub fn draw(&mut self, swap: Option<&Swapchain>, eye: &Eye) -> Result<bool> {
        self.draw_with(swap, eye, None)
    }
    pub fn draw_with(&mut self, swap: Option<&Swapchain>, eye: &Eye, top: Option<&mut dyn Overlay>) -> Result<bool> {
        self.collect()?;
        self.receive_side(Duration::ZERO)?;
        let old = self.stale();
        if self.keeps_old(swap.is_some() && top.is_none()) {
            return Ok(old);
        }
        if let Some(begin) = self.waiting {
            return Ok(self.draw_waiting(begin, swap, top)? || old);
        }
        self.visit(eye)?;
        if std::mem::take(&mut self.leap) {
            self.game.world.borrow_mut().cut_all(true);
        }
        Ok(self.paint(swap, eye, top, None)? || old)
    }
    pub(super) fn paint(
        &mut self,
        swap: Option<&Swapchain>,
        eye: &Eye,
        mut top: Option<&mut dyn Overlay>,
        beside: Option<&Beside>,
    ) -> Result<bool> {
        self.ready_side()?;
        let (main, single) = (beside.is_none(), eye.free() || beside.is_some());
        if main {
            self.eye = *eye;
        }
        let other = self.second.follows.take().filter(|_| main);
        self.r.set_follows(other.is_some());
        let q = &self.r.quality;
        {
            let desk = &mut self.game.world.borrow_mut().desk;
            (desk.fewer, desk.crowd) = ([1.0 - q.plants, 1.0 - q.particles], q.crowd);
            desk.flows = if self.r.gpu.draws_with_rays() { q.smoke.of(FLOWS) } else { 0 };
        }
        let mut cam = {
            let mut w = self.game.world.borrow_mut();
            w.reel_in();
            w.films.show(!self.gentle);
            w.cam
        };
        eye.turn(&mut cam);
        let seen = self.r.contrast.filter(|_| !self.r.quality.reference);
        if main {
            self.game.world.borrow_mut().step_keys(&cam, seen);
        }
        let w = self.game.world.borrow();
        let g = Gaze::new(&cam, self.size[1], self.r.quality.textures).all(&w).and(other);
        let mut t = Steps::new();
        self.r.gentle = self.gentle;
        self.r.live = self.gentle && !std::mem::take(&mut self.fresh);
        if beside.is_none_or(|b| !b.same) {
            part!("streaming");
            if self.gentle {
                self.stock.frame(&mut self.r, &w, &g)?;
            } else {
                self.stock.fill(&mut self.r, &w, &g, Duration::MAX)?;
            }
        }
        t.done("streaming");
        let mut v = {
            part!("view");
            self.slots.update(&w, &mut self.r)?;
            land::follow(&mut self.land, &self.gpu, &mut self.r, &w, self.gentle)?;
            drop(w);
            self.sees(eye)
        };
        let w = self.game.world.borrow();
        if self.rests {
            rest(&mut v);
        }
        eye.turn(&mut v.cam);
        if eye.free() {
            v.cam.aperture = 0.0;
            (v.cam.see_through, v.cam.see_plants) = (0.0, 0.0);
            v.fade = 1.0;
            v.cam.roll = 0.0;
            for i in &mut v.instances {
                i.dissolve = if i.flags & I_SHEER == 0 { i.dissolve } else { 0.0 };
                i.flags &= !(I_UNSEEN | I_SHEER);
            }
            v.still = Still::default();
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
        t.done("view");
        if let Some(l) = self.land.as_mut().filter(|_| views[0].flat.is_none()) {
            l.show(&mut self.r, &self.game.world.borrow(), &mut views, self.gentle)?;
        }
        t.done("land");
        if t.is_long() {
            log::info!("A picture of scene '{}' was prepared in {t}", self.scene);
        }
        if let Some(t) = &mut top {
            let own = (views[0].cam.pos, views[0].cam.target);
            t.view(&mut views[0]);
            if (views[0].cam.pos, views[0].cam.target) != own {
                views.truncate(1);
                views[0].cards = self.game.world.borrow().cards(&views[0].cam);
            }
        }
        let mut w = self.game.world.borrow_mut();
        let snap = w.snap.take_if(|_| !single).map(|slot| (slot, w.saves.clone()));
        drop(w);
        if snap.is_some() {
            self.snapping = snap;
            self.r.snap(views[0].flat.is_some());
        }
        part!("render");
        self.render(views, swap, top)
    }
    pub(super) fn snapped(&mut self) {
        if self.snapping.is_some()
            && let Some(px) = self.r.snapped()
            && let Some((slot, saves)) = self.snapping.take()
        {
            saves.set_picture(&slot, skald_render::SNAP, px);
        }
    }
    pub fn sees(&self, eye: &Eye) -> View {
        let mut w = self.game.world.borrow_mut();
        let (mesh, slots) = (&self.r.res.mesh_ids, &self.slots.map);
        if !eye.free() {
            return w.view_known(mesh, slots, self.r.res.moves());
        }
        let mut cam = w.cam;
        eye.turn(&mut cam);
        let mut v = w.view_from(&cam, mesh, slots);
        v.instances.retain(|i| i.flags & I_HELD == 0);
        v.still = Still::default();
        v
    }
    fn other_views(&self, first: &View) -> Vec<View> {
        let mut w = self.game.world.borrow_mut();
        let count = w.panes.count();
        let one = |k| {
            w.look_through(k);
            let mut v = match w.is_flat() {
                true => View { flat: w.flat_view(None, 1.0, w.pane_size(k, self.size)), ..flat_like(first, w.cam) },
                false => w.view_known(&self.r.res.mesh_ids, &self.slots.map, self.r.res.moves()),
            };
            v.cards = w.cards(&v.cam);
            w.look_through(k);
            (v.debug, v.cut) = (first.debug, v.cut || first.cut);
            if self.rests {
                rest(&mut v);
            }
            v
        };
        (1..count).map(one).collect()
    }
    pub fn settle(&mut self, eye: &Eye, frames: u32, cut: bool) -> Result<Img> {
        self.calm_down(eye, frames, cut)?;
        self.capture()
    }
    pub fn calm_down(&mut self, eye: &Eye, frames: u32, cut: bool) -> Result<()> {
        self.note_moving();
        self.rests = false;
        let old = self.game.world.borrow().cut;
        if cut {
            self.r.steady();
        }
        for i in 0..frames.max(1) {
            self.game.world.borrow_mut().cut_all(cut && i == 0);
            self.draw(None, eye)?;
            for s in &mut self.r.res.skinned {
                s.prev.clone_from(&s.bones);
            }
            let mut w = self.game.world.borrow_mut();
            w.stamps.clear();
            w.remember();
        }
        self.game.world.borrow_mut().cut = old;
        Ok(())
    }
    fn note_moving(&mut self) {
        let w = self.game.world.borrow();
        if w.time != self.moving.0 || w.time == 0.0 {
            let (time, on) = (w.time, self.in_motion().collect());
            drop(w);
            self.moving = (time, on);
        }
    }
    pub fn in_motion(&self) -> impl Iterator<Item = u32> + use<> {
        let w = self.game.world.borrow();
        let on =
            w.entities.iter().filter(|e| e.char.is_none() && e.held.is_none() && !e.prev.abs_diff_eq(e.xform(), 1e-6));
        on.map(|e| e.id).collect::<Vec<_>>().into_iter()
    }
    pub fn capture(&self) -> Result<Img> {
        anyhow::ensure!(!self.gpu.is_paper(), "the game runs without a graphics card, so there is no picture");
        self.gpu.wait_submitted()?;
        let (w, h, px) = self.r.capture()?;
        Ok(Img { w, h, px })
    }
    pub fn label(&self, t: &str) {
        let mut w = self.game.world.borrow_mut();
        let k = w.ui.font.width(t, 34.0, 1.0);
        w.ui.rect(20.0, 1000.0, k + 40.0, 60.0, [0.0, 0.0, 0.0, 0.7], 10.0, 0.0);
        w.ui.text(40.0, 1043.0, t, Text { size: 34.0, spacing: 1.0, ..Default::default() });
    }
}
fn rest(v: &mut View) {
    v.cut = false;
    v.instances.iter_mut().for_each(|i| i.prev = i.xform);
    v.still = Still::default();
}
fn flat_like(v: &View, cam: Camera) -> View {
    View { cam, time: v.time, dt: v.dt, fade: v.fade, backdrop: v.backdrop, ..Default::default() }
}

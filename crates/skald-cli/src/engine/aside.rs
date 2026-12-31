use super::Engine;
use crate::crash::Seen;
use anyhow::Result;
use skald_gpu::Swapchain;
use skald_render::{Camera, FlatView, Instance, Overlay, Renderer, Still, View};
use skald_work::{Clock, Part};
use std::{
    sync::{Arc, Mutex, atomic::Ordering},
    time::{Duration, Instant},
};

struct Drawn {
    result: Result<bool>,
    parts: Vec<Part>,
    waited: f32,
    flat: Shown,
    turn: Option<Instant>,
}
type Things = (Vec<Instance>, Still);
pub type Shown = Option<(Camera, Box<FlatView>)>;
#[derive(Default)]
pub struct Aside {
    pub window: Option<Arc<Swapchain>>,
    drawn: Arc<Mutex<Option<Drawn>>>,
    pub parts: Vec<Part>,
    pub spent: [f32; 3],
    pub things: u32,
    pub left_out: u32,
    pub larger: bool,
    stale: bool,
    begun: Option<Instant>,
    usual: f32,
    work: f32,
    turn: Option<Instant>,
    napped: [bool; 2],
    pub since: Option<Instant>,
    pub sent: Option<Arc<dyn Fn(Instant) + Send + Sync>>,
}
const SPARE: f32 = 0.7;

impl Aside {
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
fn before_card(gone: f32, gpu: f32, lead: f32, work: f32) -> f32 {
    2.0 * gpu - gone - lead * 1.1 - work - skald_gpu::SPARE.as_secs_f32() * 1000.0
}
struct Shots {
    views: Vec<View>,
    rects: Vec<[f32; 4]>,
}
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
    pub fn collect(&mut self) -> Result<()> {
        let t = Instant::now();
        self.r.wait();
        let Some(d) = self.aside.take() else { return Ok(()) };
        let all = d.parts.first().map_or(0.0, |p| p.ms);
        self.aside.spent = [(all - d.waited).max(0.0), d.waited, t.elapsed().as_secs_f32() * 1000.0];
        self.aside.parts = d.parts;
        let k = if all < self.aside.usual { 0.5 } else { 0.1 };
        self.aside.usual += (all - self.aside.usual) * k;
        self.aside.work = (all - d.waited).max(self.aside.work * 0.95);
        (self.aside.begun, self.aside.turn) = (None, d.turn);
        self.flat = d.flat;
        self.snapped();
        self.aside.stale |= d.result?;
        Ok(())
    }
    pub fn let_go(&mut self) -> Result<()> {
        self.collect()?;
        self.aside.window = None;
        Ok(())
    }
    pub(super) fn stale(&mut self) -> bool {
        std::mem::take(&mut self.aside.stale)
    }
    pub(super) fn render(
        &mut self,
        mut views: Vec<View>,
        swap: Option<&Swapchain>,
        top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        let out = crate::crash::left_out();
        views.iter_mut().for_each(|v| v.leave_out(&out));
        let (size, since, sent) = (self.size, self.aside.since.take(), self.aside.sent.clone());
        let tell = move || {
            if let (Some(f), Some(t)) = (sent, since) {
                f(t);
            }
        };
        let (spare, rects) = {
            let w = self.game.world.borrow();
            let all = w.panes.rects();
            let flat = views.first().is_some_and(|v| v.flat.is_some());
            let scene = w.scene_name.clone();
            crate::crash::seen(Seen { scene, size, scale: self.r.quality.scale, flat, out });
            (w.spare.clone(), if views.len() == all.len() { all } else { w.panes.layout.rects(views.len()) })
        };
        self.aside.things = views.iter().map(|v| v.instances.len() as u32).sum();
        self.aside.left_out = views.iter().map(|v| v.left_out).max().unwrap_or(0);
        self.aside.larger = self.r.draws_with_more();
        let mut s = Shots { views, rects };
        let window = self.aside.window.take().filter(|_| top.is_none());
        let Some(window) = window else {
            self.aside.parts.clear();
            self.aside.spent = [0.0; 3];
            let r = drawn(&mut self.r, &mut s, size, swap, top);
            let v = &mut s.views[0];
            self.flat = v.flat.take().map(|f| (v.cam, f));
            give_back(&spare, v);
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
            let v = &mut s.views[0];
            give_back(&spare, v);
            let flat = v.flat.take().map(|f| (v.cam, f));
            drop((s, window));
            let waited = gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0;
            let parts = skald_work::end();
            let turn = gpu.turn().ok().flatten();
            let d = Drawn { result, parts, waited, flat, turn };
            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(d);
        });
        Ok(false)
    }
}

fn give_back(spare: &skald_work::Spare<Things>, v: &mut View) {
    if v.instances.capacity() > 0 {
        spare.give((std::mem::take(&mut v.instances), std::mem::take(&mut v.still)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_picture_arrives_just_before_the_card_is_free() {
        let (gpu, lead, work) = (13.0, 5.0, 8.0);
        let wait = before_card(0.0, gpu, lead, work);
        let sent = wait + lead + work;
        assert!((1.5..2.1).contains(&(2.0 * gpu - sent)), "{sent}");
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

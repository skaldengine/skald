use super::screen::{Progress, Screen};
use anyhow::Result;
use skald_core::assets::Assets;
use skald_gpu::{Gpu, LOAD, Swapchain};
use std::sync::Arc;

pub struct Page {
    screen: Screen,
    shown: f32,
    fade: f32,
    time: f32,
    minutes: Minutes,
}
impl Page {
    pub fn new(a: &Assets) -> Result<Self> {
        Ok(Self { screen: Screen::new(a)?, shown: 0.0, fade: 0.0, time: 0.0, minutes: Minutes::default() })
    }
    pub fn again(&mut self) {
        (self.shown, self.minutes) = (0.0, Minutes::default());
    }
    pub fn is_full(&self) -> bool {
        self.shown > 0.985
    }
    pub fn is_gone(&self) -> bool {
        self.fade <= 0.0
    }
    pub fn advance(&mut self, dt: f32, ready: bool) -> usize {
        self.time += dt;
        let (stage, share) = LOAD.get();
        let goal = if ready { 1.0 } else { share * 0.97 };
        let speed = if ready { 60.0 } else { 9.0 };
        self.shown = self.shown.max(self.shown + (goal - self.shown) * (1.0 - (-speed * dt).exp()));
        let step = if ready && self.is_full() { -dt / 0.12 } else { dt / 0.5 };
        self.fade = (self.fade + step).clamp(0.0, 1.0);
        if ready { 5 } else { stage as usize }
    }
    pub fn draw(&mut self, gpu: &Arc<Gpu>, swap: &Swapchain, stage: usize, error: Option<&str>) -> Result<bool> {
        let left = self.minutes.tell(LOAD.left().filter(|_| stage < 5));
        let (bar, fade, time) = (self.shown, self.fade, self.time);
        self.screen.draw(gpu, swap, &Progress { bar, fade, time, stage, first: LOAD.first(), left, error })
    }
}

#[derive(Default)]
struct Minutes(Option<u32>);
impl Minutes {
    fn tell(&mut self, left: Option<f32>) -> Option<u32> {
        let now = left.map(|s| if s > 60.0 { (s / 60.0).round() as u32 } else { 0 })?;
        self.0 = Some(self.0.map_or(now, |old| old.min(now)));
        self.0.filter(|m| *m > 0)
    }
}

#[test]
fn the_minutes_that_are_left_never_go_up_and_end_with_the_last_one() {
    let mut m = Minutes::default();
    let all = [None, Some(290.0), Some(400.0), Some(170.0), None, Some(80.0), Some(50.0), Some(200.0)];
    assert_eq!(all.map(|s| m.tell(s)), [None, Some(5), Some(5), Some(3), None, Some(1), None, None]);
}

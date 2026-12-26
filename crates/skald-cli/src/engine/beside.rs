use super::{Engine, aside::Shown, picture::Eye};
use anyhow::Result;
use glam::Vec3;
use skald_render::{Camera, Overlay};
use std::mem::replace;

const MOST: usize = 512;

pub struct Beside {
    pub size: [u32; 2],
    pub same: bool,
    pub cam: Option<Camera>,
}
#[derive(Default)]
pub struct Second {
    pub follows: Option<Vec3>,
    pub flat: Shown,
}

impl Engine {
    pub fn draw_beside(&mut self, eye: &Eye, b: &Beside, top: &mut dyn Overlay) -> Result<()> {
        self.collect()?;
        if self.is_waiting() {
            return Ok(());
        }
        let size = replace(&mut self.size, b.size);
        let flat = self.flat.take();
        let cam = b.cam.map(|c| replace(&mut self.game.world.borrow_mut().cam, c));
        self.r.turn_aside(b.same);
        let done = self.paint(None, eye, Some(top), Some(b));
        self.r.turn_back();
        if let Some(cam) = cam {
            self.game.world.borrow_mut().cam = cam;
        }
        self.size = size;
        self.second.flat = replace(&mut self.flat, flat);
        done.map(drop)
    }
    pub fn unseen(&mut self) {
        self.backlog.append(&mut self.game.world.borrow_mut().stamps);
        self.backlog.drain(..self.backlog.len().saturating_sub(MOST));
    }
}

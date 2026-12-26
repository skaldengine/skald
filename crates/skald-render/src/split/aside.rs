use super::{Pane, Split};
use crate::{Renderer, View, frame::flat::Flat};
use anyhow::Result;
use skald_gpu::Image;
use std::mem::{swap, take};

#[derive(Default)]
pub struct Aside {
    pane: Pane,
    split: Split,
    pub(crate) flat: Option<Box<Flat>>,
    drawn: [Option<u64>; 2],
    on: bool,
    used: bool,
    follows: bool,
}
impl Aside {
    pub(crate) fn note(&mut self, number: u64) {
        self.drawn[self.on as usize] = Some(number);
    }
}

impl Renderer {
    pub fn is_due(&self, aside: bool) -> bool {
        self.aside.drawn[aside as usize].is_none_or(|last| (last ^ self.n) & 1 == 1)
    }
    pub fn make_due(&mut self, aside: bool) -> Result<()> {
        if !self.is_due(aside) {
            self.gpu.wait_submitted()?;
            self.n += 1;
        }
        Ok(())
    }
    pub fn set_follows(&mut self, on: bool) {
        self.aside.follows = on;
    }
    pub(crate) fn is_more(&self, v: &View) -> bool {
        self.aside.follows || v.part.is_some_and(|p| p.more)
    }
    pub(crate) fn is_shared(&self) -> bool {
        self.is_split() || self.aside.used
    }
    pub fn turn_aside(&mut self, same: bool) {
        if same {
            self.n = self.n.saturating_sub(1);
        }
        self.aside.used = true;
        self.swap_aside();
    }
    pub fn turn_back(&mut self) {
        self.swap_aside();
    }
    pub(super) fn swap_aside(&mut self) {
        let mut a = take(&mut self.aside);
        self.trade(&mut a.pane);
        swap(&mut self.split, &mut a.split);
        swap(&mut self.flat, &mut a.flat);
        a.on = !a.on;
        self.aside = a;
        self.share_art();
    }
    pub(crate) fn share_art(&mut self) {
        if let (Some(now), Some(other)) = (&mut self.flat, &mut self.aside.flat) {
            now.trade_art(other);
        }
    }
    pub(super) fn each_aside(&mut self, f: &mut impl FnMut(&mut Self)) {
        if self.aside.used {
            self.swap_aside();
            f(self);
            self.swap_aside();
        }
    }
    pub fn rest_aside(&mut self) {
        if !take(&mut self.aside.used) {
            return;
        }
        self.gpu.wait_idle();
        self.aside.pane.let_go(&self.gpu);
        self.aside.flat.iter_mut().for_each(|f| f.rest());
        self.aside.drawn[1] = None;
    }
    pub fn aside_picture(&self) -> Option<&Image> {
        let a = &self.aside;
        match &a.pane.t {
            _ if !a.used => None,
            Some(t) => Some(&t.full.ldr),
            None => a.flat.as_ref().and_then(|f| f.picture()),
        }
    }
    #[cfg(feature = "editor")]
    pub fn aside_picked(&mut self) -> Option<crate::Picked> {
        let p = &mut self.aside.pane.passes;
        if p.is_there() { p.editor.answer.take() } else { None }
    }
    #[cfg(feature = "editor")]
    pub fn aside_picking(&self) -> bool {
        let p = &self.aside.pane.passes;
        self.aside.used && p.is_there() && p.editor.busy()
    }
}

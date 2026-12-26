#[cfg(not(target_family = "wasm"))]
mod dll;
#[cfg(not(target_family = "wasm"))]
mod dlss;
#[cfg(not(target_family = "wasm"))]
mod dlss_api;
#[cfg(not(target_family = "wasm"))]
mod foreign;
#[cfg(target_family = "wasm")]
#[path = "without.rs"]
mod foreign;
mod fsr;
mod fsr_set;
mod list;
mod own;
#[cfg(not(target_family = "wasm"))]
mod xess;
#[cfg(not(target_family = "wasm"))]
mod xess_api;

pub use foreign::Libraries;
pub use fsr_set::FsrSet;
pub use list::Method;

use super::{Ctx, Targets};
use skald_gpu::{Cmd, Gpu, Pipelines};
use std::sync::Arc;

pub trait Upscaler {
    fn ready(&mut self, t: &Targets) -> anyhow::Result<bool>;
    fn record(&mut self, cmd: &mut Cmd, x: &Ctx, fresh: bool) -> anyhow::Result<()>;
}

pub struct Upscale {
    own: Box<dyn Upscaler + Send + Sync>,
    fsr: fsr::Fsr,
    foreign: foreign::Foreign,
    pub last: Method,
    anew: bool,
    lost: [Option<String>; 4],
    pub news: bool,
}
impl Upscale {
    pub fn new(pl: &mut Pipelines, gpu: &Arc<Gpu>) -> Self {
        let (own, fsr) = (Box::new(own::Own::new(pl)), fsr::Fsr::new(pl));
        let foreign = foreign::Foreign::new(gpu);
        Self { own, fsr, foreign, last: Method::Skald, anew: false, lost: Default::default(), news: false }
    }
    pub fn smooth_with(&mut self, own: impl Upscaler + Send + Sync + 'static) {
        self.own = Box::new(own);
    }
    pub fn forget(&mut self) {
        self.anew = true;
    }
    fn status(&self, m: Method) -> (bool, String) {
        if let Some(why) = &self.lost[m as usize] {
            return (false, why.clone());
        }
        match m {
            Method::Skald => (true, "Built in, the fastest one.".into()),
            Method::Fsr => (true, "Built in, runs on every graphics card.".into()),
            _ => self.foreign.status(m),
        }
    }
    fn get(&mut self, m: Method) -> Option<&mut dyn Upscaler> {
        match m {
            Method::Skald => Some(&mut *self.own),
            Method::Fsr => Some(&mut self.fsr),
            _ => self.foreign.get(m),
        }
    }
    fn choose(&mut self, want: Method, t: &Targets) -> Method {
        if self.lost[want as usize].is_some() {
            return Method::Skald;
        }
        match self.get(want).map(|u| u.ready(t)) {
            Some(Ok(true)) => want,
            Some(Err(e)) => self.lose(want, e),
            _ => Method::Skald,
        }
    }
    fn lose(&mut self, m: Method, e: anyhow::Error) -> Method {
        log::warn!("{} is switched off, Skald's own upscaler takes over: {e:#}", m.name());
        self.lost[m as usize] = Some(format!("{e:#}"));
        self.news = true;
        Method::Skald
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, want: Method) {
        let mut m = self.choose(want, x.t);
        let anew = std::mem::take(&mut self.anew);
        cmd.scope("upscale", |cmd| {
            loop {
                let fresh = x.reset == 1 || anew || m != self.last;
                let done = self.get(m).map(|u| u.record(cmd, x, fresh));
                self.last = m;
                match done {
                    Some(Err(e)) if m != Method::Skald => m = self.lose(m, e),
                    _ => break,
                }
            }
        });
    }
}

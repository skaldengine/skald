mod detect;
mod disk;
mod meter;
mod overlay;
mod prefs;
mod regulate;
#[cfg(feature = "dev")]
mod warnings;

#[cfg(feature = "dev")]
pub use warnings::{slow_lines, warnings};

use crate::{
    engine::{Engine, Eye},
    record::Recorder,
};
use anyhow::Result;
use disk::Disk;
use meter::Meter;
use prefs::Prefs;
use skald_core::{files, input::Input, net::Halt};
use skald_gpu::Swapchain;
use skald_render::Overlay;
use skald_work::{Clock, Recent, part};
use std::{
    path::PathBuf,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

pub struct Session {
    pub e: Engine,
    pub meter: Meter,
    pub spent: [f32; 3],
    pub apart: bool,
    pub blocked: f32,
    pub scale: f32,
    pub work: Recent,
    pub record: Option<Recorder>,
    pub auto_scale: bool,
    pub paused: bool,
    pub unsigned: bool,
    pub overlay: u32,
    pub error: Option<String>,
    pub banner: Option<String>,
    pub save: Option<PathBuf>,
    pub prefs: Option<PathBuf>,
    kept: Prefs,
    pub note: Option<(String, Instant)>,
    saved: Instant,
    disk: Disk,
    last: Instant,
    real: f32,
    load: [f32; 3],
    lead: [f32; 2],
    since: u32,
    calm: u32,
    ui_len: usize,
}

fn lean(mean: &mut f32, now: f32) {
    let more = now - *mean;
    *mean += more * if more > 0.0 { 0.5 } else { 0.1 };
}
impl Session {
    pub fn new(e: Engine) -> Self {
        let kept = Prefs::new(&e.a.desk.settings);
        let banner = e.r.res.misfit().err().map(|e| format!("{e:#}"));
        banner.iter().for_each(|b| log::error!("{b}"));
        Self {
            e,
            meter: Meter::default(),
            spent: [0.0; 3],
            apart: false,
            blocked: 0.0,
            scale: 1.0,
            work: Recent::default(),
            record: Some(Recorder::default()),
            auto_scale: true,
            paused: false,
            unsigned: false,
            overlay: 0,
            error: None,
            banner,
            save: None,
            prefs: None,
            kept,
            note: None,
            saved: Instant::now(),
            disk: Disk::default(),
            last: Instant::now(),
            real: 0.0,
            load: [0.0; 3],
            lead: [0.0; 2],
            since: 0,
            calm: 0,
            ui_len: 0,
        }
    }
    pub fn frame(&mut self, input: Input, swap: Option<&Swapchain>) -> Result<bool> {
        let stale = self.frame_with(input, swap, None);
        self.seen();
        stale
    }
    pub fn frame_with(
        &mut self,
        input: Input,
        swap: Option<&Swapchain>,
        top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        self.play(input);
        self.show(swap, top)
    }
    pub fn play(&mut self, input: Input) {
        skald_work::begin(Clock::Wall);
        let t = Instant::now();
        let real = (t - self.last).as_secs_f32().min(1.0) * 1000.0;
        self.last = t;
        self.record.iter_mut().for_each(|r| r.begin(t));
        if !self.halts() && self.error.is_none() {
            part!("step");
            self.step(if self.paused { Input { dt: input.dt, ..Default::default() } } else { input });
        }
        self.spent[0] = t.elapsed().as_secs_f32() * 1000.0;
        self.real = real;
        lean(&mut self.lead[0], self.spent[0]);
    }
    pub fn show(&mut self, swap: Option<&Swapchain>, top: Option<&mut dyn Overlay>) -> Result<bool> {
        self.e.collect()?;
        self.record.iter_mut().for_each(|r| r.look(&self.e));
        self.scale = self.e.r.quality.scale;
        if self.paused {
            self.calm = 0;
        } else if self.auto_scale && self.e.applied.auto {
            self.regulate();
        }
        if !self.meter.frames.is_empty() {
            self.tell();
        }
        let halts = self.halts();
        if !halts && self.error.is_none() {
            self.ui_len = self.e.game.world.borrow().ui.items.len();
        } else {
            self.e.game.world.borrow_mut().ui.items.truncate(self.ui_len);
        }
        let off = self.e.game.script.is_faulty();
        if halts || off || self.overlay > 0 || self.error.is_some() || self.banner.is_some() || self.note.is_some() {
            self.draw_overlay();
        }
        let t = Instant::now();
        let stale = {
            part!("draw");
            self.e.draw_with(swap, &Eye::default(), top)?
        };
        let all = t.elapsed().as_secs_f32() * 1000.0;
        let [work, waited, blocked] = self.e.aside.spent;
        let here = if self.e.r.away() { 0.0 } else { self.e.gpu.waited.load(Ordering::Relaxed) as f32 / 1000.0 };
        (self.spent[1], self.spent[2]) = ((all - here).max(0.0) + work, here + waited);
        self.blocked = blocked;
        if self.e.r.away() {
            lean(&mut self.lead[1], all);
        }
        let gpu = self.e.gpu_ms();
        self.meter.push([self.real, self.spent[0], gpu]);
        self.share_out();
        {
            part!("saving");
            self.store(false);
            self.keep_prefs(false);
        }
        self.work.close();
        self.work.beside(&self.e.aside.parts);
        match &mut self.record {
            Some(r) if halts || self.error.is_some() || self.e.is_waiting() => r.rest(),
            Some(r) => r.end(&self.e, self.work.last()),
            None => {}
        }
        Ok(stale)
    }
    pub fn seen(&mut self) {
        let rests = self.error.is_some() || self.halts();
        if rests && !self.e.is_stopped() {
            self.e.game.world.borrow_mut().cut_all(false);
        }
    }
    pub fn halts(&self) -> bool {
        self.e.is_stopped() || self.paused && !self.e.game.is_online()
    }
    pub fn live(&mut self) {
        let dt = self.last.elapsed().as_secs_f32();
        let runs = !self.paused || self.e.game.is_online();
        if dt >= 1.0 / 60.0 && self.error.is_none() && runs {
            self.last = Instant::now();
            self.step(Input { dt: dt.min(0.05), ..Default::default() });
            self.e.backlog.append(&mut self.e.game.world.borrow_mut().stamps);
        }
    }
    pub fn step(&mut self, input: Input) {
        if !self.e.is_stopped() {
            let r = self.e.play(input);
            self.stepped(r);
        }
    }
    #[cfg(feature = "dev")]
    pub fn go_on(&mut self, go: skald_core::script::debug::Go) {
        self.e.game.world.borrow_mut().ui.items.truncate(self.ui_len);
        let r = self.e.go_on(go);
        self.stepped(r);
    }
    fn stepped(&mut self, r: Result<()>) {
        if let Err(e) = r {
            let m = format!("{e:#}");
            log::error!("{m}");
            self.error = Some(m);
        }
        if self.e.is_stopped() {
            self.ui_len = self.e.game.world.borrow().ui.items.len();
        }
    }
    pub fn advance(&mut self, i: Input, frames: u32, eye: &Eye) -> Result<()> {
        let (begin, live) = (Instant::now(), self.e.game.is_online());
        for k in 0..frames {
            if live {
                std::thread::sleep(Duration::from_secs_f32(i.dt * k as f32).saturating_sub(begin.elapsed()));
                self.last = Instant::now();
            }
            self.step(i.clone());
            if let Some(e) = &self.error {
                anyhow::bail!("{e}");
            }
            if self.e.is_stopped() {
                return Ok(());
            }
            if frames - k <= 30 {
                self.e.draw(None, eye)?;
            } else {
                let mut w = self.e.game.world.borrow_mut();
                self.e.backlog.append(&mut w.stamps);
            }
        }
        Ok(())
    }
    pub fn game_ui(&self, all: usize) -> usize {
        if self.meter.frames.is_empty() { all } else { self.ui_len.min(all) }
    }
    pub fn store(&mut self, now: bool) {
        if now {
            self.e.release();
            if let Err(e) = self.e.game.close_world(Halt::Stop) {
                log::error!("{e:#}");
            }
            self.e.a.saves.finish();
            if let Err(e) = self.e.game.script.settle() {
                log::warn!("store: {e:#}");
            }
        }
        let Some(p) = &self.save else { return };
        let mut w = self.e.game.world.borrow_mut();
        w.store_dirty |= self.disk.failed(now);
        let early = !now && self.saved.elapsed() < Duration::from_secs(1);
        if !w.store_dirty || early || self.disk.is_busy() {
            return;
        }
        self.saved = Instant::now();
        let text = serde_json::to_vec_pretty(w.store_of_game()).map_err(std::io::Error::from);
        self.disk.write(p.clone(), text);
        w.store_dirty = self.disk.failed(now);
    }
    pub fn keep_prefs(&mut self, now: bool) {
        let Some(p) = &self.prefs else { return };
        self.kept.keep(&self.e.a.desk.settings, p, now);
    }
    pub fn load_store(p: &std::path::Path) -> serde_json::Map<String, serde_json::Value> {
        let read = files::user::read(p).and_then(|b| Ok(serde_json::from_slice(&b)?));
        read.unwrap_or_else(|e| {
            if e.kind() != std::io::ErrorKind::NotFound {
                let aside = p.with_extension("damaged");
                log::warn!("{} cannot be read and is kept as {}: {e}", p.display(), aside.display());
                files::user::rename(p, aside).ok();
            }
            Default::default()
        })
    }
}

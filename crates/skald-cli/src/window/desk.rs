use super::{
    app::{App, State},
    display,
};
use crate::session::Session;
use anyhow::Result;
use skald_core::{audio, input::Input, settings::Settings};
use std::sync::Arc;

impl App {
    pub(super) fn session(&mut self) -> Option<&mut Session> {
        match &mut self.state {
            Some(State::Running(s)) => Some(s),
            _ => None,
        }
    }
    pub(super) fn first_start(&mut self) {
        let free = !self.o.dev && self.o.bench.is_none();
        let Some(s) = self.session() else { return };
        if free && s.prefs.is_some() {
            s.choose_by_itself();
        }
        if free {
            self.grab(true);
        }
    }
    pub(super) fn input(&mut self, dt: f32, hidden: bool) -> Result<Input> {
        self.follow(hidden)?;
        let Some(State::Running(s)) = &mut self.state else { return Ok(Input::default()) };
        let w = s.e.game.world.clone();
        self.keys.serve(&mut w.borrow_mut().desk);
        let cursor = w.borrow().desk.cursor;
        let i = self.keys.take(dt, &s.e.settings(), cursor);
        if let Some(k) = self.keys.heard.take() {
            s.e.game.eval(&format!("settings:_hear({k:?})"))?;
        }
        if cursor == self.grabbed && self.focused && self.o.bench.is_none() && (cursor || !self.o.dev) {
            self.grab(!cursor);
        }
        Ok(i)
    }
    fn follow(&mut self, hidden: bool) -> Result<()> {
        let pad = self.keys.playstation();
        let Some(State::Running(s)) = &mut self.state else { return Ok(()) };
        s.follow_quality(hidden)?;
        let mut changed = false;
        let set = &s.e.a.desk.settings;
        if set.saved != self.desk.settings.saved {
            let mode = |s: &Settings| (s.get("display.mode"), s.chosen("display.mode"));
            if mode(set) != mode(&self.desk.settings) {
                self.o.mode = None;
            }
            self.desk.settings.saved = set.saved.clone();
            changed = true;
        }
        if let Ok(a) = self.outputs.0.try_recv() {
            self.outputs.1 = a;
            self.survey = true;
        }
        self.survey |= pad != s.e.a.desk.machine.playstation;
        let all = std::mem::take(&mut self.survey);
        if !all && !changed {
            return Ok(());
        }
        s.e.let_go()?;
        let want = self.wish(&self.desk);
        let (Some(win), Some(swap)) = (&self.window, self.swap.as_mut().and_then(Arc::get_mut)) else {
            return Ok(());
        };
        self.display.show(want, win);
        self.stale |= display::tune(swap, &self.desk.settings, self.o.vsync);
        let Some(State::Running(s)) = &mut self.state else { return Ok(()) };
        let old = &s.e.a.desk.machine;
        let mut m = if all { display::survey(win, swap, &s.e.r, old) } else { (**old).clone() };
        m.playstation = pad;
        display::upscalers(&mut m, &s.e.r, &self.desk);
        for (name, list) in ["audio", "microphones"].into_iter().zip(&self.outputs.1) {
            if !list.is_empty() {
                m.lists.insert(name.into(), list.clone());
            }
        }
        if m != *s.e.a.desk.machine {
            display::publish(m, &mut s.e.a.desk, &mut s.e.game.world.borrow_mut().desk);
        }
        Ok(())
    }
    pub(super) fn ask_for_outputs(&mut self) {
        if self.o.mute {
            return;
        }
        let (tell, hear) = std::sync::mpsc::channel();
        self.outputs.0 = hear;
        let job = std::thread::Builder::new().name("sound outputs".into());
        let _ = job.spawn(move || tell.send([audio::devices(), audio::microphones()]));
    }
    pub(super) fn least(&self) -> f32 {
        match &self.state {
            Some(State::Loading(l)) => (1.0 / 30.0f32).max(l.wait * 8.0),
            Some(State::Running(_)) if self.page.is_some() => 1.0 / 30.0,
            Some(State::Running(s)) if self.o.bench.is_none() => {
                let get = |k: &str| s.e.a.desk.settings.get(k).num();
                let limit = get("display.fps_limit");
                let back = if self.focused || self.o.dev { 0.0 } else { get("display.background_fps").max(1.0) };
                [limit, back].iter().filter(|f| **f > 0.0).map(|f| 1.0 / f).fold(0.0, f32::max)
            }
            _ => 0.0,
        }
    }
}

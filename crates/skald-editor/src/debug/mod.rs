mod acts;
mod gutter;
mod marks;
mod seen;
mod view;

pub(crate) use acts::ACTIONS;
pub(crate) use gutter::Gutter;
pub(crate) use view::beside;

use crate::{
    buttons::Button,
    editor::Editor,
    files::{read_json, write_json},
    panel::PanelInfo,
    toast::Tone,
};
use marks::{Marks, moved};
use seen::{Seen, Unfolded};
use skald_core::script::debug::{self, Break, Stop};
use std::{
    collections::BTreeMap,
    mem::{replace, take},
};

pub const PANELS: &[&PanelInfo] = &[];
pub const BUTTONS: &[Button] = &[];
const FILE: &str = "breaks.json";

#[derive(Default)]
pub struct Debug {
    marks: Marks,
    own: bool,
    halted: bool,
    runs: BTreeMap<String, String>,
    stand: (u64, Vec<String>),
    seen: Seen,
    unfolded: Unfolded,
    ask: String,
    aim: Option<acts::Aim>,
    cursor: (String, u32),
    arrive: Option<(String, u32)>,
}
impl Debug {
    pub fn renamed(&mut self, from: &str, to: &str) {
        self.marks.renamed(from, to);
    }
    pub fn is_stopped(&self) -> bool {
        self.seen.stop.is_some()
    }
    pub fn let_go(&mut self) {
        self.aim.take_if(|a| matches!(a, acts::Aim::Value(..)));
        (self.halted, self.seen) = (false, Seen::default());
    }
    pub fn place(&self) -> Option<String> {
        self.seen.stop.as_ref().map(|s| format!("{}:{}", s.file, s.line))
    }
}

impl Editor {
    pub fn recall_breakpoints(&mut self) {
        self.debug.marks = read_json(&self.dir().join(FILE));
    }
    pub fn arm(&mut self) {
        self.debug.let_go();
        self.debug.runs.clear();
        let errors = self.debug.marks.errors;
        if self.debug.marks.is_empty() && !errors {
            return;
        }
        if !debug::attached() {
            self.debug.own = true;
            debug::attach(true);
            debug::catch(errors, false);
        }
        for f in self.debug.marks.files() {
            self.send(&f);
        }
        self.debug.stand = self.stand_of_scripts();
    }
    pub fn disarm(&mut self) {
        self.debug.let_go();
        self.debug.runs.clear();
        if take(&mut self.debug.own) {
            debug::attach(false);
        }
    }
    pub fn halts(&mut self) -> Option<bool> {
        self.send_saved();
        let stop = debug::stopped();
        let was = replace(&mut self.debug.halted, stop.is_some());
        let Some(s) = stop else {
            self.debug.seen = Seen::default();
            return was.then_some(false);
        };
        if self.debug.seen.stop.as_ref().is_some_and(|old| old.id == s.id) {
            return None;
        }
        self.reach(s);
        Some(true)
    }
    fn reach(&mut self, s: Stop) {
        self.debug.let_go();
        self.debug.halted = true;
        self.debug.seen = Seen::at(s);
        crate::wake::draw();
        self.show_frame();
    }
    fn show_frame(&mut self) {
        self.show.push("scripts".into());
        let Some(f) = self.debug.seen.now().filter(|f| !f.engine).cloned() else { return };
        if self.open_script(&f.file, None) {
            let line = self.line_in_text(&f.file, f.line);
            self.debug.arrive = Some((f.file, line));
        }
    }
    fn line_in_text(&self, file: &str, line: u32) -> u32 {
        let now = self.docs.p.text(file);
        let both = self.debug.runs.get(file).zip(now);
        both.and_then(|(ran, now)| moved(ran, &now, line)).unwrap_or(line)
    }
    fn stand_of_scripts(&self) -> (u64, Vec<String>) {
        (self.docs.p.revision(), self.docs.p.unsaved_files())
    }
    fn send_saved(&mut self) {
        if !self.debug.own {
            return;
        }
        let stand = self.stand_of_scripts();
        if stand == self.debug.stand {
            return;
        }
        for f in self.debug.marks.files() {
            let new = self.docs.p.text(&f).is_some_and(|t| self.debug.runs.get(&f) != Some(&t));
            if new && !stand.1.contains(&f) {
                self.send(&f);
            }
        }
        self.debug.stand = stand;
    }
    fn send(&mut self, file: &str) {
        if !self.docs.p.has(file) || self.docs.p.open(file).is_err() {
            return;
        }
        let Some(now) = self.docs.p.text(file) else { return };
        let saved = !self.docs.p.unsaved_files().iter().any(|f| f == file);
        let d = &mut self.debug;
        d.marks.follow(file, &now);
        if saved || !d.runs.contains_key(file) {
            d.runs.insert(file.into(), now.clone());
        }
        let ran = &d.runs[file];
        let all = d.marks.of(file).iter();
        let all = all.filter_map(|b| Some(Break { line: moved(&now, ran, b.line)?, ..b.clone() })).collect();
        let placed = debug::place(file, ran, all).unwrap_or_else(|e| {
            log::info!("The breakpoints of {file} wait until the script has no mistake any more: {e:#}");
            vec![]
        });
        for p in placed.into_iter().filter(|p| !p.ok) {
            let why = p.why.unwrap_or_default();
            self.toasts.add(Tone::Bad, format!("The breakpoint at {file}:{} does not count, {why}", p.line));
        }
    }
    fn marks_changed(&mut self, file: &str) {
        self.keep_marks();
        if !self.play.on() {
            return;
        }
        if debug::attached() {
            self.send(file);
        } else {
            self.toasts.add(Tone::Info, "Breakpoints count from the next start of the game");
        }
    }
    fn keep_marks(&mut self) {
        if self.tabs.apart {
            return;
        }
        if let Err(e) = write_json(&self.dir().join(FILE), &self.debug.marks) {
            log::warn!("The breakpoints could not be saved: {e:#}");
        }
    }
}

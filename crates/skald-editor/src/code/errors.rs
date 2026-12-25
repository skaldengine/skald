use super::place;
use crate::{editor::Cx, log::Level};
use egui::Ui;
use skald_core::script;
use std::time::{Duration, Instant, SystemTime};

const REST: Duration = Duration::from_millis(250);
const BACK: usize = 400;

#[derive(Default)]
pub struct Errors {
    pub all: Vec<(u32, String)>,
    seen: (String, String),
    rest: Option<Instant>,
    wrong: Option<(u32, String)>,
    of: Option<(u64, u64)>,
    turn: u64,
}
impl Errors {
    pub fn look(&mut self, ui: &Ui, cx: &mut Cx, file: &str, text: &str) {
        if self.seen.0 != file || self.seen.1 != text {
            if self.seen.0 == file {
                cx.ed.code.since.insert(file.into(), SystemTime::now());
            }
            self.seen = (file.into(), text.into());
            self.rest = Some(Instant::now());
            self.turn += 1;
        }
        if let Some(t) = self.rest {
            if t.elapsed() < REST {
                ui.ctx().request_repaint_after(REST);
            } else {
                self.rest = None;
                self.wrong = syntax(file, text);
                self.turn += 1;
            }
        }
        let now = Some((cx.ed.log.count, self.turn));
        if self.of == now {
            return;
        }
        self.of = now;
        let since = cx.ed.code.since.get(file).copied().unwrap_or(SystemTime::UNIX_EPOCH);
        self.all = self.wrong.clone().into_iter().collect();
        let lines = cx.ed.log.lines.iter().rev().take(BACK);
        for l in lines.filter(|l| l.level == Level::Error && l.at > since) {
            let Some((f, n, t)) = place::split(l.text.lines().next().unwrap_or_default()) else { continue };
            if f.ends_with(file) && !self.all.iter().any(|a| a.0 == n) {
                self.all.push((n, t.to_string()));
            }
        }
        self.all.sort_by_key(|a| a.0);
    }
}
fn syntax(file: &str, text: &str) -> Option<(u32, String)> {
    let e = script::syntax(file, text).err()?;
    let t = format!("{e:#}");
    let first = t.lines().next().unwrap_or_default();
    Some(place::split(first).map_or((1, first.to_string()), |(_, n, m)| (n, m.to_string())))
}

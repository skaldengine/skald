use super::{Pending, ways::small};
use crate::{
    editor::Cx,
    library::deed,
    theme::{self, icons},
    toast::Tone,
};
use egui::{Align, Frame, Label, Layout, Margin, RichText, Stroke, Ui};
use serde::{Deserialize, Serialize};
use skald_edit::{Plan, actions::Author};
use std::time::Instant;

const LINES: usize = 14;
const NAMED: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    New,
    Changed,
    Gone,
    Moved(String),
}
pub type Touched = (String, How);

#[derive(Clone)]
pub struct Batch {
    pub(super) nr: u64,
    pub(super) task: u64,
    pub(super) by: Author,
    pub(super) aside: bool,
    label: String,
    files: Vec<Touched>,
}
impl Batch {
    fn goes_back(&self) -> bool {
        self.files.iter().all(|f| matches!(f.1, How::New | How::Moved(_)))
    }
}

impl Pending {
    pub fn add_files(&mut self, by: &Author, label: &str, files: Vec<Touched>) {
        if files.is_empty() {
            return;
        }
        let names: Vec<&str> = files.iter().take(NAMED).map(|f| f.0.as_str()).collect();
        let more = files.len() - names.len();
        let more = if more > 0 { format!(" and {more} more files") } else { String::new() };
        let text = format!("{label}, {}{more}", names.join(", "));
        self.news.add(by, &text, vec![]);
        if self.ways.is_off() {
            return;
        }
        let task = self.task(by, Instant::now());
        self.count_files += 1;
        let new = Batch { nr: self.count_files, task, by: by.clone(), aside: false, label: label.into(), files };
        self.files.push(new);
        self.mark();
    }
    pub(super) fn open_files(&self) -> impl Iterator<Item = &Batch> {
        self.files.iter().filter(|b| !b.aside)
    }
    pub(super) fn files_of(&self, task: u64) -> Vec<Batch> {
        self.open_files().filter(|b| b.task == task).cloned().collect()
    }
    pub(super) fn all_files(&self) -> Vec<Batch> {
        self.open_files().cloned().collect()
    }
    fn drop_files(&mut self, nr: u64) {
        self.files.retain(|b| b.nr != nr);
        self.mark();
    }
}

pub(super) fn accept(cx: &mut Cx, all: &[Batch]) {
    all.iter().for_each(|b| cx.ed.review.drop_files(b.nr));
}
pub(super) fn reject(cx: &mut Cx, all: &[Batch]) {
    if all.is_empty() {
        return;
    }
    if !deed::free(cx) {
        return cx.ed.toasts.add(Tone::Info, "The game is running. Stop it, then files can go back");
    }
    for b in all.iter().rev() {
        if !b.goes_back() {
            let text = format!(
                "{}: a deleted file comes back in History, an overwritten one from a version of the game",
                b.label
            );
            cx.ed.toasts.add(Tone::Info, text);
            continue;
        }
        let is_there = |file: &str| cx.ed.docs.p.game().join(file).exists();
        let (mut new, mut moved) = (vec![], vec![]);
        for (file, how) in &b.files {
            match how {
                How::Moved(to) if is_there(to) => moved.push((to.clone(), file.clone())),
                How::New if is_there(file) => new.push((file.clone(), None)),
                _ => {}
            }
        }
        if !moved.is_empty() {
            deed::carry(cx, moved);
        }
        let label = format!(
            "Take back {}",
            if new.len() == 1 { "1 new file".into() } else { format!("{} new files", new.len()) }
        );
        if !new.is_empty()
            && let Err(e) = deed::run(cx, &Plan { label, moves: new, ..Plan::default() })
        {
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            continue;
        }
        cx.ed.review.drop_files(b.nr);
    }
}
pub(super) fn show(ui: &mut Ui, cx: &mut Cx, b: &Batch) {
    let look = Frame::new().fill(theme::raised()).stroke(Stroke::new(1.0, theme::line())).corner_radius(9);
    look.inner_margin(Margin::same(8)).outer_margin(Margin::symmetric(0, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let back = "Reject. New files go to cache/trash, moved ones go back";
                if b.goes_back() && small(ui, icons::X, &format!("Reject {}", b.label), back) {
                    reject(cx, std::slice::from_ref(b));
                }
                if small(
                    ui,
                    icons::CHECK,
                    &format!("Accept {}", b.label),
                    "Accept. It counts already, only the mark goes",
                ) {
                    accept(cx, std::slice::from_ref(b));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.label(RichText::new(icons::FILE_TEXT).size(15.0).color(theme::agent()));
                    ui.add(Label::new(theme::strong(&b.label).color(theme::bright())).truncate());
                });
            });
        });
        for (file, how) in b.files.iter().take(LINES) {
            let (word, color) = match how {
                How::New => ("new".into(), theme::good()),
                How::Changed => ("changed".into(), theme::agent()),
                How::Gone => ("deleted".into(), theme::bad()),
                How::Moved(to) => (format!("{} {to}", icons::ARROW_RIGHT), theme::agent()),
            };
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(file).size(11.5).color(theme::text()));
                ui.label(RichText::new(word).size(11.5).color(color));
            });
        }
        if b.files.len() > LINES {
            ui.weak(format!("and {} more", b.files.len() - LINES));
        }
    });
}

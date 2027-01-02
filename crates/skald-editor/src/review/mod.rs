mod agents;
mod card;
mod errand;
mod files;
mod happened;
mod look;
mod news;
mod pending;
mod proposals;
mod proposed;
mod reject;
mod ways;

pub use agents::{button, wide};
pub use card::{short, under};
pub use errand::{ASKED, Errand};
pub use files::{How, Touched};
pub use news::News;
pub use pending::{Pending, Pick, Task, Told, says, who};
pub use proposals::{Proposal, Proposals, Stand};
pub use proposed::bar;
pub use reject::{accept, reject, step_back};
pub use ways::{Ways, buttons, choose};

use crate::{
    action::Action,
    editor::Cx,
    named::Named,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons},
};
use egui::{Align, Layout, RichText, ScrollArea, Ui};
use skald_edit::{Foreign, actions::Review as Way};

pub const PANEL: PanelInfo = PanelInfo {
    id: "review",
    title: "Review",
    icon: icons::ROBOT,
    help: "What an agent or another program changed: look at it, accept it or reject it",
    home: Home::Right,
    actions: &[
        Action::new("review.keep", "Accept everything others changed", "", |cx| {
            let all = cx.ed.review.picks();
            accept(cx, &all, None);
            let whole = cx.ed.review.all_files();
            files::accept(cx, &whole);
            let small = cx.ed.review.proposals.open().filter(|p| !p.stands_out()).map(|p| p.nr);
            let small: Vec<u32> = small.collect();
            proposed::accept(cx, &small);
        })
        .icon(icons::CHECKS)
        .when(|cx| cx.ed.review.waits() > 0),
        Action::new("review.back", "Reject everything others changed", "", |cx| {
            let all = cx.ed.review.picks();
            reject(cx, all, None);
            let whole = cx.ed.review.all_files();
            files::reject(cx, &whole);
            let asked: Vec<u32> = cx.ed.review.proposals.open().map(|p| p.nr).collect();
            proposed::reject(cx, &asked);
        })
        .icon(icons::ARROW_U_UP_LEFT)
        .when(|cx| cx.ed.review.waits() > 0),
        Action::new("review.compare", "Compare before and after a proposal", "", look::compare)
            .icon(icons::EYE)
            .when(|cx| cx.ed.review.look.is_some() || cx.ed.review.proposals.open().any(look::can)),
        Action::new("review.after", "Look at changes of agents afterwards", "", |cx| choose(cx, Way::After))
            .icon(icons::ROBOT)
            .toggle(|cx| cx.ed.review.ways.now.review == Way::After),
        Action::new("review.ask", "Agents ask before every change", "", |cx| choose(cx, Way::Ask))
            .icon(icons::ROBOT)
            .toggle(|cx| cx.ed.review.ways.asks()),
        Action::new("review.off", "Changes of agents need no review", "", |cx| choose(cx, Way::Off))
            .icon(icons::ROBOT)
            .toggle(|cx| cx.ed.review.ways.is_off()),
        Action::new("review.pause", "Pause agents", "", |cx| {
            let news = &mut cx.ed.review.news;
            news.paused = !news.paused;
        })
        .icon(icons::PAUSE)
        .toggle(|cx| cx.ed.review.news.paused),
    ],
    make: || Box::new(Review),
};

const SHOWN: usize = 100;

struct Review;
impl Panel for Review {
    fn margin(&self) -> i8 {
        6
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        buttons(ui, cx);
        ways::aside(ui, cx);
        ui.add_space(4.0);
        let (n, waits) = (cx.ed.review.len(), cx.ed.review.waits());
        if waits == 0 {
            return ways::nothing(ui, &cx.ed.review);
        }
        let tasks = cx.ed.review.tasks();
        if tasks.len() > 1 {
            head(ui, &count(n), |ui| {
                if ui.button("Reject all").clicked() {
                    cx.ed.run("review.back");
                }
                if ui.button("Accept all").clicked() {
                    cx.ed.run("review.keep");
                }
            });
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            proposed::list(ui, cx);
            let mut room = SHOWN;
            for (task, all) in &tasks {
                if room == 0 {
                    break;
                }
                bundle(ui, cx, task, all, room);
                room = room.saturating_sub(all.len());
            }
            if n > SHOWN {
                ui.add_space(6.0);
                ui.weak(format!("{} more follow once these are decided", n - SHOWN));
            }
        });
    }
}
fn count(n: usize) -> String {
    if n == 1 { "1 change".into() } else { format!("{n} changes") }
}
fn head(ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right(ui);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(theme::strong(title)).truncate());
            });
        });
    });
}
fn bundle(ui: &mut Ui, cx: &mut Cx, task: &Task, all: &[Foreign], room: usize) {
    let picks = || all.iter().map(|f| (task.nr, f.thing)).collect::<Vec<Pick>>();
    let title = task.by.task.as_deref().unwrap_or_else(|| task.by.title());
    let whole = cx.ed.review.files_of(task.nr);
    ui.add_space(6.0);
    ui.push_id(task.nr, |ui| {
        head(ui, title, |ui| {
            let b = ui.button("Reject").on_hover_text("Everything of this task goes back. Your own work stays");
            b.named(egui::Role::Button, &format!("Reject {title}"));
            if b.clicked() {
                reject(cx, picks(), None);
                files::reject(cx, &whole);
            }
            let b = ui.button("Accept").on_hover_text("Everything of this task counts already, only the marks go");
            b.named(egui::Role::Button, &format!("Accept {title}"));
            if b.clicked() {
                accept(cx, &picks(), None);
                files::accept(cx, &whole);
            }
        });
        let by = if task.by.task.is_some() { format!("{}, ", task.by.title()) } else { String::new() };
        ui.label(RichText::new(format!("{by}{}", count(all.len() + whole.len()))).size(11.5).color(theme::agent()));
        let mut file = "";
        for f in all.iter().take(room) {
            if f.file != file {
                file = &f.file;
                ui.add_space(2.0);
                ui.label(RichText::new(format!("{}  {file}", icons::FILE_TEXT)).size(11.5).color(theme::faint()));
            }
            card::show(ui, cx, task.nr, f);
        }
        whole.iter().for_each(|b| files::show(ui, cx, b));
    });
}

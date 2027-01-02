mod web;
mod work;

pub use work::{Builds, Said, step};

use crate::{
    action::Action,
    buttons::Button,
    editor::Cx,
    files,
    panel::{Home, Panel, PanelInfo},
    projects::settings::{FILE, choice, head, note, set_build},
    question::{Answer, Question},
    start::main_button,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{RichText, ScrollArea, Sense, Ui, pos2, vec2};
use serde_json::json;
use std::{
    mem::{replace, take},
    time::Duration,
};
use work::{Built, Ended, GAME, PARTS, SERVERS, TARGETS, WEB, Work, begin, show};

pub const PANELS: &[&PanelInfo] = &[&PANEL];
pub const BUTTONS: &[Button] = &[];

const PANEL: PanelInfo = PanelInfo {
    id: "build",
    title: "Build",
    icon: icons::PACKAGE,
    help: "Make the finished game for players or its server, and see what is wrong before they do",
    home: Home::Hidden,
    actions: &[SERVER, web::PAGE, web::TRY],
    make: || Box::new(Window::default()),
};
pub const BUILD: Action = Action::new("project.build", "Build the game", "", |cx| {
    let text = format!(
        "Skald looks for mistakes first, then packs the game with its program into the folder dist. {}. \
         You can work on meanwhile.",
        how_long(cx)
    );
    let unsaved = if cx.ed.docs.p.is_dirty() { format!("\n\n{}", cx.ed.unsaved_text()) } else { String::new() };
    let answers: Vec<Answer> = vec![(if unsaved.is_empty() { "Build" } else { "Save and build" }, now), ONLY, NO];
    cx.ed.question = Some(Question { title: "Build the game?".into(), text: text + &unsaved, answers });
})
.icon(icons::PACKAGE)
.menu("File")
.when(idle);
const ONLY: Answer = ("Only check", |cx| cx.ed.run(CHECK.id));
const NO: Answer = ("Cancel", |_| {});
const SERVER: Action = Action::new("project.server", "Build the server", "", |cx| {
    let target = cx.ed.projects.build.target.max(SERVERS);
    cx.ed.projects.build.target = target;
    begin(cx, Work::Build(target));
})
.icon(icons::PACKAGE)
.when(|cx| idle(cx) && has_net(cx));
pub const CHECK: Action = Action::new("project.check", "Check the game", "", |cx| begin(cx, Work::Check))
    .icon(icons::CHECK_CIRCLE)
    .menu("File")
    .when(idle);

fn idle(cx: &Cx) -> bool {
    cx.ed.projects.build.now.is_none()
}
fn now(cx: &mut Cx) {
    if cx.ed.docs.p.is_dirty() {
        cx.ed.save();
    }
    cx.ed.projects.build.target = GAME;
    begin(cx, Work::Build(GAME));
}
fn how_long(cx: &Cx) -> String {
    match cx.ed.prefs.build_secs.get(&cx.ed.game).copied() {
        None => "The first time takes a few minutes".into(),
        Some(s @ 0..90) => format!("Last time it took {s} seconds"),
        Some(s) => format!("Last time it took {} minutes", (s + 30) / 60),
    }
}
fn has_net(cx: &Cx) -> bool {
    cx.ed.docs.p.game().join("net.toml").is_file()
}

const USUAL: &str = "scenes";
const WAYS: [(&str, &str); 5] = [
    (USUAL, "One file for the start and what scenes share, and one for each other scene"),
    ("none", "One file with everything"),
    ("kinds", "Textures, models, sounds and the rest, each in a file of its own"),
    ("loose", "Every file by itself, nothing is packed"),
    ("single", "Everything inside the program. It may have up to 4 GB"),
];
const WHOLE: &str = "as they are";
const EDGES: [&str; 5] = [WHOLE, "512", "1024", "2048", "4096"];

#[derive(Default)]
struct Window {
    read: bool,
}
impl Panel for Window {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if !replace(&mut self.read, true)
            && let Err(e) = cx.ed.docs.p.open(FILE)
        {
            log::warn!("{e:#}");
        }
        let mut builds = take(&mut cx.ed.projects.build);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            choose(ui, cx, &mut builds);
            running(ui, cx, &mut builds);
            match &builds.last {
                Some(Ended::Built(built)) => ready(ui, cx, built),
                Some(Ended::Fine(hints)) => {
                    title(ui, theme::good(), icons::CHECK_CIRCLE, "Everything is fine");
                    lines(ui, cx, hints);
                }
                Some(Ended::Wrong(why, said)) => {
                    title(ui, theme::bad(), icons::X_CIRCLE, why);
                    lines(ui, cx, said);
                }
                None => {}
            }
        });
        cx.ed.projects.build = builds;
    }
}

pub fn short(ui: &mut Ui, cx: &mut Cx) {
    if main_button(ui, icons::PACKAGE, "Build the game", true).clicked() {
        cx.ed.run(BUILD.id);
    }
    ui.add_space(4.0);
    let text = "Checks everything, then packs the game with its program into dist. Players need nothing else";
    note(ui, theme::weak(), text);
}
fn choose(ui: &mut Ui, cx: &mut Cx, builds: &mut Builds) {
    head(ui, "What to build");
    let titles = TARGETS.each_ref().map(|t| t.title);
    if let Some(title) = choice(ui, "Result", "Who it is for", &titles, titles[builds.target]) {
        builds.target = titles.iter().position(|t| *t == title).unwrap_or_default();
    }
    let target = &TARGETS[builds.target];
    note(ui, theme::weak(), target.about);
    let page = builds.target == WEB;
    let game = builds.target == GAME;
    let possible = match builds.target {
        GAME => true,
        WEB => web::possible(ui, cx),
        _ => server(ui, cx, &mut builds.program),
    };
    if game {
        packed(ui, cx);
        note(ui, theme::weak(), &how_long(cx));
    }
    ui.add_space(8.0);
    let idle = builds.now.is_none();
    let title = if game {
        BUILD.title
    } else if page {
        web::PAGE.title
    } else {
        SERVER.title
    };
    ui.horizontal(|ui| {
        let ready = idle && possible;
        let build = ui.add_enabled_ui(ready, |ui| main_button(ui, icons::PACKAGE, title, true)).inner;
        if build.clicked() {
            builds.pressed = true;
        }
        let check = ui.add_enabled_ui(idle, |ui| main_button(ui, icons::CHECK_CIRCLE, "Only check", false)).inner;
        if check.on_hover_text("Reads every file and runs every scene for three seconds").clicked() {
            cx.ed.run(CHECK.id);
        }
        if page {
            web::attempt(ui, cx, builds, ready);
        }
    });
    web::served(ui, cx, builds);
}
fn server(ui: &mut Ui, cx: &mut Cx, program: &mut String) -> bool {
    if !has_net(cx) {
        note(ui, theme::warn(), "This game has no net.toml, so a server has nothing to do");
        if ui.link("How a game is made for several players").clicked() {
            cx.ed.explain("networking");
        }
        return false;
    }
    ui.add_space(4.0);
    widgets::line(ui, "Program of the server", program, "Empty: the one that comes with Skald");
    true
}
fn packed(ui: &mut Ui, cx: &mut Cx) {
    let p = &cx.ed.docs.p;
    let get = |key: &str| p.table(FILE, "build").and_then(|t| p.get(t, key));
    let way = get("split").and_then(|v| v.as_str().map(String::from)).unwrap_or(USUAL.into());
    let edge = get("textures").and_then(|v| v.as_u64()).filter(|n| *n > 0);
    let edge = edge.map_or(WHOLE.into(), |n| n.to_string());
    let ways = WAYS.map(|w| w.0);
    if let Some(way) = choice(ui, "Files", "How the game is divided into files", &ways, &way) {
        cx.ed.edit("Files of the finished game", |p| {
            set_build(p, "split", Some(way).filter(|w| *w != USUAL).map(|w| json!(w)))
        });
    }
    let about = WAYS.iter().find(|w| w.0 == way).map_or("", |w| w.1);
    note(ui, theme::weak(), about);
    let mut edges = EDGES.to_vec();
    if !edges.contains(&edge.as_str()) {
        edges.push(&edge);
    }
    let help = "Longest side in pixels. Textures are nearly always the largest part of a game";
    if let Some(edge) = choice(ui, "Textures", help, &edges, &edge) {
        let edge = edge.parse::<u32>().ok().map(|n| json!(n));
        cx.ed.edit("Textures of the finished game", |p| set_build(p, "textures", edge));
    }
}
fn running(ui: &mut Ui, cx: &mut Cx, builds: &mut Builds) {
    let Some(run) = &builds.now else { return };
    ui.ctx().request_repaint_after(Duration::from_secs(1));
    ui.add_space(12.0);
    let (part, text) = run.doing();
    ui.label(format!("{text} …"));
    if run.work != Work::Check {
        steps(ui, part);
    }
    let secs = run.job.since.elapsed().as_secs();
    let mut stop = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{}:{:02} min", secs / 60, secs % 60)).size(11.5).color(theme::weak()));
        stop = ui.button("Stop").clicked();
    });
    note(ui, theme::faint(), "You can work on. What you change now is not in it");
    if stop {
        let text = match run.work {
            Work::Check => "The check was stopped",
            _ => "The build was stopped, its folder is not complete",
        };
        cx.ed.toasts.add(Tone::Info, text);
        builds.now = None;
    }
}
fn steps(ui: &mut Ui, part: usize) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(360.0), 6.0), Sense::hover());
    let wide = r.width() / PARTS as f32;
    for n in 0..PARTS {
        let left = r.left() + wide * n as f32;
        let one = egui::Rect::from_min_max(pos2(left, r.top()), pos2(left + wide - 3.0, r.bottom()));
        let color = match n.cmp(&part) {
            std::cmp::Ordering::Less => theme::accent(),
            std::cmp::Ordering::Equal => theme::accent_dim(),
            std::cmp::Ordering::Greater => theme::well(),
        };
        ui.painter().rect_filled(one, 2.0, color);
    }
}
fn title(ui: &mut Ui, ink: egui::Color32, icon: &str, text: &str) {
    ui.add_space(12.0);
    ui.add(egui::Label::new(RichText::new(format!("{icon}  {text}")).color(ink)).wrap());
}
pub fn lines(ui: &mut Ui, cx: &mut Cx, said: &[Said]) {
    for s in said {
        let text = RichText::new(&s.text).size(12.0);
        match &s.place {
            None => drop(ui.add(egui::Label::new(text.color(theme::text())).selectable(true).wrap())),
            Some(at) => {
                if ui.link(text).on_hover_text(format!("Open {at}")).clicked() {
                    show(cx, s);
                }
            }
        }
    }
}
fn ready(ui: &mut Ui, cx: &mut Cx, built: &Built) {
    let text = match &built.zip {
        Some(_) => "The page is ready. It is this folder, and the same as one file",
        None => "It is ready. This folder is all that others need",
    };
    title(ui, theme::good(), icons::CHECK_CIRCLE, text);
    note(ui, theme::text(), &built.dir.display().to_string());
    note(ui, theme::weak(), &built.about);
    if !built.inside.is_empty() {
        note(ui, theme::weak(), &built.inside);
    }
    web::upload(ui, cx, built);
    ui.horizontal(|ui| {
        if ui.button(format!("{}  Open its folder", icons::FOLDER_OPEN)).clicked() {
            cx.ed.show_path(&built.dir);
        }
        let Some(program) = &built.program else { return };
        if ui.button(format!("{}  Play it", icons::PLAY)).clicked()
            && files::start(&program.to_string_lossy(), vec![]).is_none()
        {
            cx.ed.toasts.add(Tone::Bad, "The finished game does not start");
        }
    });
}

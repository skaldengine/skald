//! Testspieler aus `bots/`: starten, zusehen, und wer zuletzt bestanden hat.
mod run;

use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    files, fuzzy,
    graph::sheet::file_name,
    panel::{Home, Panel, PanelInfo},
    play::Start,
    prompt::Prompt,
    theme::{self, ROW, icons, widgets},
    toast::Tone,
};
use egui::{Context, RichText, ScrollArea, Sense, Ui, UiBuilder, vec2};
use run::{CHECK, Running, Verdict};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};

pub const PANEL: PanelInfo = PanelInfo {
    id: "bots",
    title: "Tests",
    icon: icons::ROBOT,
    help: "Bots that play the game by themselves and say whether it still works",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[
    Action::new("bots.all", "Run all tests", "", |cx| {
        let all: Vec<_> = all(cx).into_iter().map(|b| b.name).collect();
        cx.ed.bots.queue.push_back(CHECK.into());
        cx.ed.bots.queue.extend(all);
        cx.ed.show.push("bots".into());
    })
    .icon(icons::ROBOT)
    .menu("Play"),
    Action::new("bots.new", "New test …", "", |cx| {
        let hint = "File in bots/. It is a script that plays instead of a person";
        cx.ed.prompt = Some(Prompt::new("New test", hint, "", create));
    })
    .icon(icons::ROBOT)
    .menu("Create"),
];

#[derive(Default)]
pub struct Bots {
    pub queue: VecDeque<String>,
    pub now: Option<Running>,
    /// Was zuletzt herauskam, auch vor dem letzten Start des Editors
    pub done: Option<BTreeMap<String, Verdict>>,
    /// Dieser spielt gerade im Bild
    pub watch: Option<String>,
    pick: String,
    find: String,
    list: Option<(u64, Vec<Bot>)>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bot {
    pub name: String,
    pub scene: Option<String>,
    /// Kommentar über dem Skript
    pub about: String,
}
impl Bot {
    fn read(name: &str, text: &str) -> Self {
        let mut b = Self { name: name.into(), scene: None, about: String::new() };
        for l in text.lines().map_while(|l| l.trim().strip_prefix("--")).map(str::trim) {
            match l.split_once(':').map(|(k, v)| (k.trim(), v.trim())) {
                Some(("scene" | "szene", v)) => b.scene = Some(v.into()),
                Some(("time" | "zeit" | "sound", _)) => {}
                _ => {
                    let l = l.strip_prefix("Bot for `skald test`:").unwrap_or(l).trim();
                    b.about += if b.about.is_empty() { "" } else { " " };
                    b.about += l;
                }
            }
        }
        if let Some(c) = b.about.chars().next() {
            b.about.replace_range(..c.len_utf8(), &c.to_uppercase().to_string());
        }
        b
    }
}
fn all(cx: &mut Cx) -> Vec<Bot> {
    let r = cx.ed.docs.p.revision();
    if let Some((_, b)) = cx.ed.bots.list.as_ref().filter(|l| l.0 == r) {
        return b.clone();
    }
    let Some(l) = &cx.live else { return vec![] };
    let one = |n: String| Some(Bot::read(&n, &l.a.text(&format!("bots/{n}.luau")).ok()?));
    let all: Vec<_> = l.a.list("bots", "luau").into_iter().filter_map(one).collect();
    cx.ed.bots.list = Some((r, all.clone()));
    all
}
fn create(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("bots/{name}.luau");
    let scene = cx.ed.docs.scene.clone();
    let text = format!(
        "-- scene: {scene}\n-- time: 60\n-- Bot for `skald test`: walks ahead for three seconds. The hero has to get somewhere.\n\
         local hero = world:find(\"hero\")\nlocal from = hero.pos\n\nreturn function(dt)\n    if time.now > 3 then\n        \
         local far = dist(hero.pos, from)\n        if far < 1 then fail(`the hero moved only {{far}} m`) end\n        \
         pass(`{{far}} m in three seconds`)\n    end\n    return {{ y = 1 }}\nend\n"
    );
    if cx.ed.root.join("games").join(&cx.ed.game).join(&file).exists() {
        return cx.ed.toasts.add(Tone::Bad, format!("{file} exists already"));
    }
    let done = cx.ed.edit(&format!("New test {name}"), |p| {
        p.create(&file)?;
        p.set_text(&file, &text)
    });
    if done.is_some() {
        cx.ed.bots.pick = name;
        cx.ed.show.push("bots".into());
    }
}

impl Editor {
    fn run_bots(&mut self, ctx: &Context) {
        let file = self.dir().join("tests.json");
        self.bots.done.get_or_insert_with(|| files::read_json(&file));
        if let Some(r) = &mut self.bots.now
            && let Some(v) = r.done()
        {
            let name = r.name.clone();
            self.bots.now = None;
            self.judge(&name, v);
        }
        if self.bots.now.is_none()
            && let Some(n) = self.bots.queue.pop_front()
        {
            match Running::start(&self.root, &self.game, &n, ctx) {
                Ok(r) => self.bots.now = Some(r),
                Err(e) => self.toasts.add(Tone::Bad, format!("The test could not start: {e:#}")),
            }
        }
    }
    fn judge(&mut self, name: &str, v: Verdict) {
        if !v.ok {
            let what = if name == CHECK { "The check found something".into() } else { format!("{name} failed") };
            let first = v.text.lines().next().unwrap_or_default();
            self.toasts.add(Tone::Bad, format!("{what}: {first}"));
        }
        let done = self.bots.done.get_or_insert_default();
        done.insert(name.into(), v);
        let r = files::write_json(&self.dir().join("tests.json"), done);
        if let Err(e) = r {
            log::warn!("{e:#}");
        }
    }
}
/// Einmal je Bild, auch wenn der Bereich zu ist
pub fn step(ctx: &Context, cx: &mut Cx) {
    cx.ed.run_bots(ctx);
    watch(cx);
}
/// Wer im Bild spielt, urteilt auch dort
fn watch(cx: &mut Cx) {
    let Some(name) = cx.ed.bots.watch.clone().filter(|_| cx.ed.play.on()) else { return };
    let Some(l) = &cx.live else { return };
    let v = l.game.world.borrow().store.get("_test").cloned();
    let Some(v) = v else { return };
    let (ok, text) = (v["ok"] == true, v["text"].as_str().unwrap_or_default().to_string());
    cx.ed.bots.watch = None;
    if ok {
        cx.ed.toasts.add(Tone::Good, format!("{name}: {text}"));
    }
    let time = cx.ed.play.time;
    cx.ed.judge(&name, run::seen(ok, &text, time));
    cx.ed.ask(Ask::Pause(true));
}

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let all = all(cx);
        head(ui, cx, &all);
        let area = ui.available_rect_before_wrap();
        let wide = !cx.ed.bots.pick.is_empty();
        let right = if wide { (area.width() * 0.42).clamp(240.0, 560.0) } else { 0.0 };
        let (left, more) = area.split_left_right_at_x(area.right() - right);
        ui.scope_builder(UiBuilder::new().max_rect(left), |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                row(ui, cx, CHECK, "Files and scenes", "Reads every file and runs every scene for three seconds");
                for b in all.iter().filter(|b| fuzzy::score(&cx.ed.bots.find, &b.name).is_some()) {
                    row(ui, cx, &b.name, &b.name, &b.about);
                }
            });
        });
        if let Some(b) = all.iter().find(|b| b.name == cx.ed.bots.pick) {
            ui.painter().vline(more.left(), more.y_range(), egui::Stroke::new(1.0, theme::LINE));
            ui.scope_builder(UiBuilder::new().max_rect(more.shrink2(vec2(10.0, 6.0))), |ui| details(ui, cx, b));
        }
    }
}
fn head(ui: &mut Ui, cx: &mut Cx, all: &[Bot]) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        let busy = cx.ed.bots.now.is_some();
        if ui.button(format!("{}  Run all", icons::PLAY)).clicked() {
            cx.ed.run("bots.all");
        }
        if busy && ui.button(format!("{}  Stop", icons::STOP)).clicked() {
            cx.ed.bots.queue.clear();
            cx.ed.bots.now = None;
        }
        if widgets::mini(ui, icons::PLUS, "New test").clicked() {
            cx.ed.run("bots.new");
        }
        ui.allocate_ui(vec2(200.0, 24.0), |ui| widgets::search(ui, &mut cx.ed.bots.find, "Search"));
        let done = cx.ed.bots.done.as_ref();
        let bad = all.iter().filter(|b| done.and_then(|d| d.get(&b.name)).is_some_and(|v| !v.ok)).count();
        let (t, ink) = match (busy, bad) {
            (true, _) => (format!("{} waiting", cx.ed.bots.queue.len()), theme::WEAK),
            (_, 0) => (String::new(), theme::WEAK),
            (_, n) => (format!("{n} failed"), theme::BAD),
        };
        ui.label(RichText::new(t).size(12.0).color(ink));
        // Der eigene Prozess liest von der Platte
        let open = cx.ed.docs.p.unsaved_files().len();
        if open > 0 {
            let t = format!("Tests read the saved files, {open} changed");
            ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
            if ui.small_button("Save").clicked() {
                cx.ed.save();
            }
        }
    });
    ui.add_space(3.0);
}
fn row(ui: &mut Ui, cx: &mut Cx, id: &str, title: &str, about: &str) {
    let (r, back) = ui.allocate_exact_size(vec2(ui.available_width(), ROW + 5.0), Sense::click());
    if cx.ed.bots.pick == id && id != CHECK {
        ui.painter().rect_filled(r, 0.0, theme::SELECT);
    } else if back.hovered() {
        ui.painter().rect_filled(r, 0.0, theme::HOVER);
    }
    let v = cx.ed.bots.done.as_ref().and_then(|d| d.get(id)).cloned();
    let runs = cx.ed.bots.now.as_ref().filter(|n| n.name == id).map(|n| n.since.elapsed().as_secs());
    let waits = cx.ed.bots.queue.iter().any(|n| n == id);
    let (icon, ink) = match (&v, runs, waits) {
        (_, Some(_), _) => (icons::CIRCLE_NOTCH, theme::ACCENT),
        (_, _, true) => (icons::HOURGLASS, theme::WEAK),
        (Some(v), ..) if v.ok => (icons::CHECK_CIRCLE, theme::GOOD),
        (Some(_), ..) => (icons::X_CIRCLE, theme::BAD),
        _ => (icons::CIRCLE, theme::FAINT),
    };
    ui.scope_builder(UiBuilder::new().max_rect(r.shrink2(vec2(8.0, 1.0))).id_salt(id), |ui| {
        ui.horizontal_centered(|ui| {
            ui.label(theme::icon(icon).color(ink));
            if widgets::mini(ui, icons::PLAY, "Run it without a picture").clicked() && runs.is_none() && !waits {
                cx.ed.bots.queue.push_back(id.into());
            }
            ui.label(RichText::new(title).size(12.5).color(theme::BRIGHT));
            let t = match (&v, runs) {
                (_, Some(s)) => {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
                    format!("{s} s …")
                }
                (Some(v), _) => v.text.lines().next().unwrap_or_default().into(),
                _ => about.into(),
            };
            let ink = if v.is_some_and(|v| !v.ok) && runs.is_none() { theme::BAD } else { theme::WEAK };
            let t = widgets::cut(ui, &t, 11.5, ink, ui.available_width() - 4.0);
            ui.label(t);
        });
    });
    if back.clicked() {
        cx.ed.bots.pick = if cx.ed.bots.pick == id { String::new() } else { id.into() };
    }
}
fn details(ui: &mut Ui, cx: &mut Cx, b: &Bot) {
    ui.horizontal(|ui| {
        ui.label(theme::strong(&b.name));
        if let Some(s) = &b.scene {
            ui.label(RichText::new(format!("in {s}")).size(12.0).color(theme::WEAK));
        }
    });
    ui.label(RichText::new(&b.about).size(12.0).color(theme::TEXT));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let here = !cx.ed.play.on() && cx.live.is_some();
        let tip = "It plays in the picture, so you see what it does";
        if ui.add_enabled(here, egui::Button::new(format!("{}  Watch", icons::EYE))).on_hover_text(tip).clicked() {
            if let Some(s) = b.scene.as_ref().filter(|s| **s != cx.ed.docs.scene) {
                cx.ed.ask(Ask::Scene(s.clone()));
            }
            cx.ed.bots.watch = Some(b.name.clone());
            cx.ed.ask(Ask::Play(Start::Scene));
        }
        if ui.button(format!("{}  Open the script", icons::CODE)).clicked() {
            cx.ed.open_file(&format!("bots/{}.luau", b.name));
        }
    });
    let Some(v) = cx.ed.bots.done.as_ref().and_then(|d| d.get(&b.name)).cloned() else { return };
    ui.add_space(8.0);
    let ink = if v.ok { theme::GOOD } else { theme::BAD };
    let t = format!("{}, {:.0} s of play in {:.1} s", if v.ok { "Passed" } else { "Failed" }, v.game, v.took);
    ui.label(RichText::new(t).size(12.0).color(ink));
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.add(egui::Label::new(RichText::new(&v.text).size(12.0).color(theme::TEXT)).selectable(true).wrap());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_head_of_a_bot_is_read() {
        let t = "-- scene: editor\n-- time: 40\n-- Bot for `skald test`: walks through the hall.\n-- Twice.\nlocal a = 1\n-- no";
        let b = Bot::read("x", t);
        assert_eq!((b.scene.as_deref(), &b.about[..]), (Some("editor"), "Walks through the hall. Twice."));
    }
}

//! Zwischenszenen auf einer Zeitachse: Einstellungen, Kameraflüge und Spuren, mit der Kamera im Bild.
//! Bearbeitet wird `cutscenes/<name>.toml`, das Spiel spielt denselben Text.
mod add;
mod camera;
mod curve;
pub mod cut;
mod edit;
pub mod eval;
mod fields;
mod line;
pub mod path;
pub mod render;
mod rigs;
mod rows;
mod set;
mod shots;
pub mod stage;

use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    inspector::form,
    panel::{Home, Panel, PanelInfo},
    play::Start,
    theme::{self, icons, widgets},
};
use cut::{Cut, Pick};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};
use std::sync::Arc;

pub const PANEL: PanelInfo = PanelInfo {
    id: "sequence",
    title: "Sequencer",
    icon: icons::FILM_STRIP,
    help: "Cutscenes on a timeline: shots, camera flights, light, sound, lines",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Sequencer),
};

/// Was gerade bearbeitet und gezeigt wird. Steht im Editor, weil auch das Bild davon lebt
#[derive(Default)]
pub struct Sequence {
    /// `cutscenes/intro.toml`, leer = keine
    pub file: String,
    pub time: f32,
    pub playing: bool,
    /// Das Bild zeigt, was die Kamera der Zwischenszene sieht
    pub through: bool,
    /// Auch neben der Kamera stehen alle, wo sie in diesem Augenblick der Zwischenszene sind
    pub acts: bool,
    pub pick: Option<Pick>,
    /// Punkte je Sekunde, 0 = passend machen
    pub zoom: f32,
    /// Sekunde am linken Rand
    pub left: f32,
    pub render: render::Render,
    /// Dieser Zeitpunkt stand zuletzt im Bild, mit diesem Stand der Texte. Setzt, wer das Bild zeichnet
    pub staged: Option<(f32, u64)>,
    cut: Option<(u64, String, Arc<Cut>)>,
    /// So viele Bilder gilt der Bereich noch als sichtbar
    awake: u8,
}
impl Sequence {
    pub fn name(&self) -> &str {
        self.file.trim_start_matches("cutscenes/").trim_end_matches(".toml")
    }
    pub fn open(&self) -> bool {
        self.awake > 0 && !self.file.is_empty()
    }
}
impl Editor {
    /// Die offene Zwischenszene, neu gelesen, wenn sich der Text geändert hat
    pub fn cut(&mut self) -> Arc<Cut> {
        let s = &mut self.sequence;
        let r = self.docs.p.revision();
        if s.cut.as_ref().is_none_or(|c| c.0 != r || c.1 != s.file) {
            s.cut = Some((r, s.file.clone(), Arc::new(Cut::read(&self.docs.p, &s.file))));
        }
        s.cut.as_ref().unwrap().2.clone()
    }
    pub fn open_cut(&mut self, file: &str) {
        if let Err(e) = self.docs.p.open(file) {
            self.toasts.add(crate::toast::Tone::Bad, format!("{e:#}"));
            return;
        }
        let (through, acts, render) =
            (self.sequence.through, self.sequence.acts, std::mem::take(&mut self.sequence.render));
        self.sequence = Sequence { file: file.into(), through, acts, render, awake: 2, ..Default::default() };
        self.show.push("sequence".into());
    }
}
/// Vor dem Bild: Wo stehen alle in der Zwischenszene gerade, und was sieht ihre Kamera?
pub fn look_through(ui: &Ui, cx: &mut Cx) {
    let s = &mut cx.ed.sequence;
    s.awake = s.awake.saturating_sub(1);
    let on = s.open() && (s.through || s.playing || s.acts) && !cx.ed.play.on();
    cx.ed.look.stage = if on { act_out(cx) } else { None };
    let film = if on && cx.ed.sequence.through { film(cx) } else { None };
    // Knochen kennt erst das nächste Bild. Wer auf einen Kopf blickt, braucht noch eins
    if film != cx.ed.look.film {
        ui.ctx().request_repaint();
    }
    cx.ed.look.film = film;
}
fn act_out(cx: &mut Cx) -> Option<stage::Rehearsal> {
    let (c, now) = (cx.ed.cut(), cx.ed.docs.p.revision());
    let w = cx.live.as_ref()?.game.world.borrow();
    let last = cx.ed.sequence.staged.filter(|s| s.1 == now).map(|s| s.0);
    Some(stage::rehearse(&c, &w, last, cx.ed.sequence.time))
}
pub fn film(cx: &mut Cx) -> Option<eval::Film> {
    let c = cx.ed.cut();
    let w = cx.live.as_ref()?.game.world.borrow();
    let now = cx.ed.look.stage.as_ref().and_then(|r| r.steps.last()).map_or(&[][..], |s| &s.1[..]);
    eval::film(&c, &set::Set { w: &w, now }, cx.ed.sequence.time, w.scene.camera.fov)
}

fn some(cx: &Cx) -> bool {
    cx.ed.sequence.open() && !cx.ed.play.on()
}
const fn act(id: &'static str, title: &'static str, keys: &'static str, run: fn(&mut Cx)) -> Action {
    Action::new(id, title, keys, run).when(some)
}
const ACTIONS: &[Action] = &[
    Action::new("sequence.new", "New cutscene …", "", |cx| {
        let hint = "File in cutscenes/. It starts with the view you have now";
        cx.ed.prompt = Some(crate::prompt::Prompt::new("New cutscene", hint, "", add::create));
    })
    .icon(icons::FILM_STRIP)
    .menu("Create"),
    act("sequence.play", "Play or stop the cutscene preview", "Space", |cx| {
        let end = cx.ed.cut().secs;
        let s = &mut cx.ed.sequence;
        s.playing = !s.playing;
        if s.playing && s.time >= end - 0.01 {
            s.time = 0.0;
        }
    })
    .icon(icons::PLAY),
    act("sequence.through", "Look through the camera of the cutscene", "", |cx| {
        cx.ed.sequence.through = !cx.ed.sequence.through;
    })
    .icon(icons::VIDEO_CAMERA)
    .toggle(|cx| cx.ed.sequence.through),
    act("sequence.key", "Set a camera key from this view", "K", edit::key_here).icon(icons::KEY),
    act("sequence.delete", "Delete the chosen part of the cutscene", "Backspace", |cx| edit::delete(cx.ed))
        .icon(icons::TRASH),
    act("sequence.game", "Play the cutscene in the game", "", |cx| {
        let name = cx.ed.sequence.name().to_string();
        cx.ed.sequence.playing = false;
        cx.ed.ask(Ask::Play(Start::Scene));
        cx.ed.ask(Ask::Code(format!("go(function() require('skald/cutscene').play('{name}') end)")));
    })
    .icon(icons::GAME_CONTROLLER),
];

struct Sequencer;
impl Panel for Sequencer {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!(null)
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        cx.ed.sequence.awake = 3;
        if !cx.ed.sequence.file.is_empty() && !cx.ed.docs.p.files().any(|f| f == cx.ed.sequence.file) {
            cx.ed.sequence.file.clear();
        }
        head(ui, cx);
        if cx.ed.sequence.file.is_empty() {
            widgets::empty(ui, icons::FILM_STRIP, "No cutscene is open", "Choose one above, or start a new one");
            return;
        }
        run(ui, cx);
        let c = cx.ed.cut();
        let all = ui.available_rect_before_wrap();
        let side = if cx.ed.sequence.pick.is_some() { (all.width() * 0.3).clamp(230.0, 340.0) } else { 0.0 };
        let (left, right) = all.split_left_right_at_x(all.right() - side);
        ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| line::ui(ui, cx, &c));
        if side > 0.0 {
            ui.painter().vline(right.left(), right.y_range(), egui::Stroke::new(1.0, theme::LINE));
            ui.scope_builder(egui::UiBuilder::new().max_rect(right.shrink2(vec2(6.0, 4.0))), |ui| details(ui, cx, &c));
        }
    }
}
fn run(ui: &Ui, cx: &mut Cx) {
    let end = cx.ed.cut().secs;
    let s = &mut cx.ed.sequence;
    if s.playing {
        s.time += ui.input(|i| i.stable_dt.min(0.1));
        if s.time >= end {
            (s.time, s.playing) = (end, false);
        }
        ui.ctx().request_repaint();
    }
}
/// Leiste darüber: welche, spielen, Kamera, Schlüssel, Neues
fn head(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        let all = cx.live.as_ref().map(|l| l.a.list("cutscenes", "toml")).unwrap_or_default();
        let now = cx.ed.sequence.name().to_string();
        let shown = if now.is_empty() { "Choose a cutscene" } else { &now };
        let list = egui::ComboBox::from_id_salt("cut").width(170.0).selected_text(shown).icon(widgets::caret);
        let list = list.show_ui(ui, |ui| {
            for n in &all {
                if ui.selectable_label(*n == now, n).clicked() {
                    cx.ed.open_cut(&format!("cutscenes/{n}.toml"));
                }
            }
            if all.is_empty() {
                ui.weak("This game has no cutscenes yet");
            }
        });
        crate::named::Named::named(&list.response, egui::Role::ComboBox, "Cutscene");
        if widgets::mini(ui, icons::PLUS, "New cutscene").clicked() {
            cx.ed.run("sequence.new");
        }
        if cx.ed.sequence.file.is_empty() {
            return;
        }
        ui.separator();
        if widgets::mini(ui, icons::SKIP_BACK, "To the start").clicked() {
            cx.ed.sequence.time = 0.0;
        }
        let playing = cx.ed.sequence.playing;
        let (icon, tip) = if playing { (icons::PAUSE, "Stop  (Space)") } else { (icons::PLAY, "Play here  (Space)") };
        if widgets::mini(ui, icon, tip).clicked() {
            cx.ed.run("sequence.play");
        }
        let c = cx.ed.cut();
        let t = format!("{:6.2} / {:.2} s", cx.ed.sequence.time, c.secs);
        ui.label(RichText::new(t).monospace().size(12.0).color(theme::BRIGHT));
        ui.separator();
        let on = cx.ed.sequence.through;
        let tip = "Look through the camera of the cutscene. Flying leaves it";
        if widgets::tool(ui, true, on, theme::icon(icons::VIDEO_CAMERA), tip, 26.0).clicked() {
            cx.ed.run("sequence.through");
        }
        if widgets::mini(ui, icons::KEY, "Set a camera key from this view  (K)").clicked() {
            cx.ed.run("sequence.key");
        }
        add::menu(ui, cx, &c);
        if widgets::mini(ui, icons::ARROWS_OUT_LINE_HORIZONTAL, "Show the whole cutscene").clicked() {
            cx.ed.sequence.zoom = 0.0;
        }
        if widgets::mini(ui, icons::GAME_CONTROLLER, "Play it in the game, with characters and sound").clicked() {
            cx.ed.run("sequence.game");
        }
        render::button(ui, cx, c.secs);
        let bad = c.shots.iter().enumerate().find_map(|(i, s)| Some((i, s.desc.as_ref().err()?)));
        if let Some((i, e)) = bad {
            let t = format!("{}  Shot {}: {e}", icons::WARNING, i + 1);
            ui.label(RichText::new(t).size(11.5).color(theme::BAD));
        }
    });
    ui.add_space(2.0);
}
/// Felder dessen, was gewählt ist
fn details(ui: &mut Ui, cx: &mut Cx, c: &Cut) {
    let Some(p) = cx.ed.sequence.pick else { return };
    let (title, fields) = fields::of(c, p);
    if fields.is_empty() {
        cx.ed.sequence.pick = None;
        return;
    }
    ui.horizontal(|ui| {
        ui.label(theme::strong(&title));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::mini(ui, icons::TRASH, "Delete  (Backspace)").clicked() {
                cx.ed.run("sequence.delete");
            }
        });
    });
    egui::ScrollArea::vertical().auto_shrink(false).id_salt("details").show(ui, |ui| {
        form::show(ui, cx, &[p.thing.into()], &fields, "");
    });
}

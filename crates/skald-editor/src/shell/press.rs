use super::focus;
use crate::{
    action::{self, Action},
    buttons::Target,
    editor::Cx,
    keys::Chord,
    toast::Tone,
};
use egui::{Context, Event, Id, Key, Modifiers};

impl Cx<'_> {
    pub fn act(&mut self, a: &'static Action) {
        if (a.on)(self) {
            (a.run)(self);
        }
    }
    fn clipboard(&mut self, ctx: &Context) {
        let (events, shift) = ctx.input(|i| (i.events.clone(), i.modifiers.shift));
        for e in events {
            let (key, id) = match e {
                Event::Copy => (Key::C, "edit.copy"),
                Event::Cut => (Key::X, "edit.cut"),
                Event::Paste(t) => {
                    self.ed.clip = t;
                    (Key::V, "edit.paste")
                }
                _ => continue,
            };
            let mods = Modifiers { shift, ..Modifiers::COMMAND };
            match (self.ed.keys.find(&Chord { key, mods }), action::find(id)) {
                (Some(t), _) => self.press(t),
                (None, Some(a)) if !shift => self.act(a),
                _ => {}
            }
        }
    }
    pub fn press(&mut self, t: Target) {
        match t {
            Target::Action(a) => self.act(a),
            Target::Button(b) => {
                if let Err(e) = b.press(self) {
                    self.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                }
            }
        }
    }
    pub(super) fn shortcuts(&mut self, ctx: &Context) -> Option<Id> {
        if self.ed.play.captured {
            let (all, more) = (self.ed.keys.pressed(ctx, false, false), self.ed.prefs.play_shortcuts);
            all.into_iter().filter(|t| more || t.id().starts_with("play.")).for_each(|t| self.press(t));
            return None;
        }
        if self.ed.look.busy || self.ed.question.is_some() {
            return None;
        }
        let menu = egui::Popup::is_any_open(ctx);
        let named = self.ed.prompt.is_some() || self.ed.naming.window.is_some() || self.ed.library.desk.sheet.is_some();
        let asking = self.ed.palette.is_some()
            || named
            || self.ed.import.open()
            || self.ed.sound.stock.open()
            || self.ed.projects.open();
        let typing = ctx.egui_wants_keyboard_input() || self.ed.look.flying || asking;
        self.ed.review.news.typing = typing;
        if let Some(t) = self.ed.copied.take() {
            ctx.copy_text(t);
        }
        if !typing {
            self.clipboard(ctx);
        }
        let hit = self.ed.keys.pressed(ctx, typing, menu || asking);
        if menu && !hit.is_empty() {
            egui::Popup::close_all(ctx);
        }
        let field = if hit.is_empty() { None } else { focus::hand_over(ctx) };
        if field.is_none() {
            hit.into_iter().for_each(|t| self.press(t));
            return None;
        }
        hit.iter().for_each(|t| self.ed.run(t.id()));
        field.filter(|_| hit.iter().all(|t| t.id() == "file.save"))
    }
}

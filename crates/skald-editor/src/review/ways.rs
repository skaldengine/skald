use super::Pending;
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
    toast::Tone,
};
use anyhow::Result;
use egui::{RichText, Role, Ui};
use skald_edit::actions::{Agents, Fate, Review};
use std::path::PathBuf;

pub const SHOWN: [Review; 2] = [Review::After, Review::Off];

#[derive(Default)]
pub struct Ways {
    pub now: Agents,
    pub(super) before: Review,
    file: Option<PathBuf>,
}
impl Ways {
    pub fn load(file: PathBuf) -> Self {
        let (now, _): (Agents, String) = crate::files::read_toml(&file);
        Self { before: Review::After, file: Some(file), now }
    }
    pub fn is_off(&self) -> bool {
        self.now.review == Review::Off
    }
    pub fn fate(&self) -> Fate {
        if self.is_off() { Fate::None } else { Fate::Open }
    }
    pub(super) fn again(&self) -> Option<Agents> {
        self.file.as_ref().filter(|f| f.is_file()).map(|f| crate::files::read_toml(f).0)
    }
    pub(super) fn save(&self) -> Result<()> {
        match &self.file {
            Some(f) => crate::files::write(f, toml::to_string(&self.now)?.as_bytes()),
            None => Ok(()),
        }
    }
}

pub fn choose(cx: &mut Cx, way: Review) {
    cx.ed.review.turn_to(way);
    keep(cx);
}
fn keep(cx: &mut Cx) {
    if let Err(e) = cx.ed.review.ways.save() {
        cx.ed.toasts.add(Tone::Bad, format!("{e:#}. The choice counts until the editor closes"));
    }
}
pub fn buttons(ui: &mut Ui, cx: &mut Cx) {
    ui.horizontal_wrapped(|ui| {
        for way in SHOWN {
            let on = cx.ed.review.ways.is_off() == (way == Review::Off);
            let b = ui.selectable_label(on, RichText::new(way.title()).size(12.0));
            if b.on_hover_text(way.help()).clicked() {
                choose(cx, way);
            }
        }
    });
}
pub(super) fn aside(ui: &mut Ui, cx: &mut Cx) {
    let n = cx.ed.review.aside();
    if n == 0 {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        let text = if n == 1 { "1 open change now counts".into() } else { format!("{n} open changes now count") };
        ui.label(RichText::new(text).color(theme::WEAK));
        if ui.button("Bring the list back").clicked() {
            cx.ed.review.bring_back();
            keep(cx);
        }
    });
}
pub(super) fn nothing(ui: &mut Ui, review: &Pending) {
    if review.ways.is_off() {
        let more = "What agents change counts at once. History says who did it and can take it back";
        return widgets::empty(ui, icons::ROBOT, "No list", more);
    }
    let more = "What an agent or another program changes appears here, to accept or to reject";
    widgets::empty(ui, icons::ROBOT, "Nothing to look at", more);
}
pub(super) fn small(ui: &mut Ui, icon: &str, name: &str, tip: &str) -> bool {
    let b = widgets::tool(ui, true, false, theme::icon(icon).size(12.0).color(theme::WEAK), tip, 20.0);
    b.named(Role::Button, name);
    b.clicked()
}

//! Alle Szenen des Spiels: wo es beginnt, öffnen, umbenennen, kopieren, löschen.
use super::{FILE, choice, note};
use crate::{
    data::row,
    editor::{Ask, Cx},
    naming,
    theme::{self, icons},
};
use egui::{Button, ScrollArea, Ui};
use serde_json::json;
use skald_edit::Named;

pub fn ui(ui: &mut Ui, cx: &mut Cx, all: &[String]) {
    let Some(root) = cx.ed.docs.p.root(FILE) else { return };
    let now = first(cx);
    let names: Vec<&str> = all.iter().map(String::as_str).collect();
    let mut new = choice(ui, "Start scene", "The game begins here", &names, &now).map(String::from);
    if !all.contains(&now) {
        note(ui, theme::BAD, &format!("There is no scene '{now}', the game cannot begin"));
    }
    ui.add_space(3.0);
    let out = cx.ed.docs.p.left_out();
    let mut turn = None;
    let mut open = None;
    ScrollArea::vertical().id_salt("scenes").max_height(196.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for s in all {
            let stays = out.contains(s);
            let more = if *s == now {
                "start"
            } else if stays {
                "not in the finished game"
            } else {
                ""
            };
            let r = row(ui, *s == cx.ed.docs.scene, 10.0, icons::FILM_SLATE, s, more);
            if r.clicked() {
                open = Some(s.clone());
            }
            r.context_menu(|ui| {
                ui.set_min_width(200.0);
                let b = Button::new(format!("{}   The game begins here", icons::FLAG));
                if ui.add_enabled(*s != now, b).clicked() {
                    new = Some(s.clone());
                    ui.close();
                }
                let (icon, text) = match stays {
                    true => (icons::PACKAGE, "Take it into the finished game"),
                    false => (icons::PROHIBIT, "Leave it out of the finished game"),
                };
                if ui.add_enabled(*s != now, Button::new(format!("{icon}   {text}"))).clicked() {
                    turn = Some((s.clone(), stays));
                    ui.close();
                }
                ui.separator();
                naming::menu(ui, cx, Named::Scene, s);
            });
        }
    });
    if let Some(s) = new {
        cx.ed.edit("Start scene", |p| {
            p.bring(&s, true)?;
            p.set(root, "start", json!(s))
        });
    }
    if let Some((s, along)) = turn {
        cx.ed.edit("Scenes of the finished game", |p| p.bring(&s, along));
    }
    if let Some(s) = open.filter(|s| *s != cx.ed.docs.scene) {
        cx.ed.ask(Ask::Scene(s));
    }
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        for (id, icon, text) in [
            ("file.scene", icons::FILE_PLUS, "New scene"),
            ("scene.copy", icons::COPY_SIMPLE, "Copy the open scene"),
            ("scene.rename", icons::TEXTBOX, "Rename it"),
            ("scene.delete", icons::TRASH, "Delete it"),
            ("scene.script", icons::FILE_CODE, "Script of the open scene"),
        ] {
            let can = !cx.ed.play.on() || !["scene.copy", "scene.rename", "scene.delete"].contains(&id);
            if ui.add_enabled(can, Button::new(format!("{icon}  {text}"))).clicked() {
                cx.ed.run(id);
            }
        }
    });
}
/// Name der ersten Szene
pub fn first(cx: &Cx) -> String {
    let p = &cx.ed.docs.p;
    let v = p.root(FILE).and_then(|r| p.get(r, "start"));
    v.and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}

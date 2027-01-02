use super::shot::Shown;
use crate::{
    editor::Cx,
    flat2d::table::Screen as Glass,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{CursorIcon, Key, Modifiers, Rect, Response, Sense, Ui, UiBuilder, vec2};
use skald_screen::{Block, Call, Screen, key};

const KEYS: &[(Key, &str)] = &[
    (Key::ArrowUp, "menu_up"),
    (Key::ArrowDown, "menu_down"),
    (Key::ArrowLeft, "menu_left"),
    (Key::ArrowRight, "menu_right"),
    (Key::Enter, "menu_ok"),
    (Key::Escape, "menu_back"),
];
const MOST: usize = 4;
const DEAF: &str = "In the game this needs modal = true";

pub enum Deed {
    Choose(String),
    Press(&'static str),
}
pub fn is_deaf(s: &Screen) -> bool {
    let modal = s.get("modal").and_then(|v| v.as_bool()).unwrap_or(false);
    let runs = |b: &Block, k: &str| !matches!(k, "draw" | "make") && key(b.kind, k).is_some_and(|k| k.is_call());
    !modal && s.blocks.iter().any(|b| b.values.keys().any(|k| runs(b, k)))
}
pub fn told(c: &Call) -> String {
    let args: Vec<String> = c.args.iter().map(ToString::to_string).collect();
    format!("{}({})", c.name, args.join(", "))
}
fn at(s: &Shown, p: egui::Pos2) -> Option<String> {
    let inside = |r: &Option<[f64; 4]>| r.is_some_and(|r| super::shot::place(r).contains(p));
    let fits = |b: &&skald_screen::Placed| {
        b.can_choose && !b.disabled && inside(&b.rect) && (b.clip.is_none() || inside(&b.clip))
    };
    s.frame.blocks.iter().rev().find(fits).map(|b| b.id.clone())
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Shown, r: &Response, v: &Glass) {
    let shot = &mut cx.ed.screens.shot;
    if let Some(name) = r.hover_pos().and_then(|m| at(s, v.back(m))) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        if r.clicked() {
            shot.deed(&Deed::Choose(name));
            shot.deed(&Deed::Press("menu_ok"));
        } else if s.frame.chosen() != Some(name.as_str()) && ui.input(|i| i.pointer.is_moving()) {
            shot.deed(&Deed::Choose(name));
        }
    }
    if r.hovered() && !ui.ctx().text_edit_focused() {
        let pressed = |k: &&(Key, &str)| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k.0));
        KEYS.iter().filter(pressed).for_each(|k| shot.deed(&Deed::Press(k.1)));
    }
    let mut at = r.rect.min + vec2(8.0, 8.0);
    for (i, line) in shot.said.iter().rev().take(MOST).enumerate() {
        let ink = if i == 0 { theme::bright() } else { theme::faint() };
        let text = widgets::cut(ui, &format!("{}  {line}", icons::FUNCTION), 12.0, ink, r.rect.width() - 30.0);
        let row = Rect::from_min_size(at, text.size() + vec2(12.0, 6.0));
        ui.painter().rect_filled(row, 4.0, theme::panel());
        ui.painter().galley(row.min + vec2(6.0, 3.0), text, ink);
        ui.interact(row, ui.scope_id().with(("said", i)), Sense::hover()).named(egui::Role::Row, line);
        at.y = row.bottom() + 3.0;
    }
    if is_deaf(&s.screen) {
        let text = widgets::cut(ui, &format!("{}  {DEAF}", icons::INFO), 12.0, theme::weak(), r.rect.width() - 30.0);
        let size = text.size() + vec2(12.0, 6.0);
        let row = Rect::from_min_size(r.rect.left_bottom() + vec2(8.0, -8.0 - size.y), size);
        ui.painter().rect_filled(row, 4.0, theme::panel());
        ui.painter().galley(row.min + vec2(6.0, 3.0), text, theme::weak());
        ui.interact(row, ui.scope_id().with("deaf"), Sense::hover()).named(egui::Role::Row, DEAF);
    }
    if s.frame.blocks.is_empty() {
        let place = Rect::from_center_size(r.rect.center(), vec2(200.0, 70.0));
        ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
            ui.vertical_centered(|ui| {
                ui.label("The screen has closed itself");
                if ui.button("Open it again").clicked() {
                    cx.ed.screens.shot.again();
                }
            });
        });
    }
}

#[test]
fn a_function_is_told_with_what_it_gets() {
    let call = Call { name: "take".into(), args: vec![serde_json::json!({ "id": "rope" }), 2.into()] };
    assert_eq!(told(&call), "take({\"id\":\"rope\"}, 2)");
}
#[test]
fn a_display_with_a_button_is_deaf_in_the_game() {
    let text = "[screen]\nmodal = false\n\n[[block]]\nname = \"a\"\nkind = \"button\"\non = \"close\"\n";
    let deaf = |text: &str| is_deaf(&skald_screen::read("screens/a.toml", text).unwrap());
    assert!(deaf(text));
    assert!(!deaf(&text.replace("false", "true")) && !deaf(&text.replace("on = \"close\"\n", "")));
}

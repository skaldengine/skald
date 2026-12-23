//! Eine Aufnahme aus `motions/` wählen: `held/run`, oder mit `*` alle, die so beginnen.
use crate::{
    editor::Cx,
    fuzzy,
    theme::{self, icons},
};
use egui::{Button, Id, Key, Popup, RichText, ScrollArea, TextEdit, Ui, vec2};
use std::sync::Arc;

/// Alle Namen. Sie werden nur neu gelesen, wenn sich eine Bibliothek ändert: Das merkt, wer den Bereich neu öffnet
pub fn names(ui: &Ui, cx: &Cx) -> Arc<Vec<String>> {
    let id = Id::unique("motion names");
    if let Some(v) = ui.data(|d| d.get_temp::<Arc<Vec<String>>>(id)) {
        return v;
    }
    let Some(l) = &cx.live else { return Default::default() };
    let mut all = vec![];
    for n in l.a.libs.names() {
        match l.a.libs.get(&n) {
            Ok(lib) => all.extend(lib.takes.keys().map(|t| format!("{n}/{t}"))),
            Err(e) => log::warn!("motions/{n}.skmo: {e:#}"),
        }
    }
    all.sort();
    let all = Arc::new(all);
    ui.data_mut(|d| d.insert_temp(id, all.clone()));
    all
}
/// Knopf mit Liste. `many`: auch Muster mit `*`. Rückgabe: ein anderer Name
pub fn one(ui: &mut Ui, cx: &mut Cx, now: &str, many: bool, width: f32) -> Option<String> {
    let all = names(ui, cx);
    let hits = |n: &str| match n.strip_suffix('*') {
        Some(start) if many => all.iter().filter(|a| a.starts_with(start)).count(),
        _ => all.iter().any(|a| a == n) as usize,
    };
    let n = hits(now);
    let ink = if now.is_empty() || all.is_empty() || n > 0 { theme::TEXT } else { theme::BAD };
    let shown = match (now.is_empty(), now.ends_with('*')) {
        (true, _) => "Choose a recording".to_string(),
        (_, true) => format!("{now}   ({n})"),
        _ => now.to_string(),
    };
    let text = RichText::new(format!("{}  {shown}", icons::FILM_STRIP)).size(12.0).color(ink);
    let b = ui.add(Button::new(text).truncate().min_size(vec2(width, theme::ROW)));
    let b = if ink == theme::BAD { b.on_hover_text("No library in motions/ has this") } else { b };
    let mut out = None;
    Popup::menu(&b).width(300.0).show(|ui| {
        let id = ui.scope_id().with("find");
        let mut q: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let hint = if many { "Search, or a start with *, like hero/run*" } else { "Search" };
        let r =
            ui.add(TextEdit::singleline(&mut q).hint_text(hint).desired_width(f32::INFINITY).margin(vec2(8.0, 5.0)));
        if !ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
            r.request_focus();
            ui.data_mut(|d| d.insert_temp(id, true));
        }
        let mut hit: Vec<(i32, &String)> = all.iter().filter_map(|n| Some((fuzzy::score(&q, n)?, n))).collect();
        if !q.is_empty() {
            hit.sort_by_key(|h| -h.0);
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !q.is_empty() {
            let star = many && q.ends_with('*');
            out = if star { Some(q.clone()) } else { hit.first().map(|h| h.1.clone()) };
        }
        ui.data_mut(|d| d.insert_temp(id, q));
        if all.is_empty() {
            ui.weak("This game has no recordings. skald import brings them in");
        }
        ScrollArea::vertical().max_height(300.0).show_rows(ui, 22.0, hit.len(), |ui, range| {
            for (_, n) in &hit[range] {
                if ui.selectable_label(*n == now, *n).clicked() {
                    out = Some((*n).clone());
                }
            }
        });
        if out.is_some() {
            ui.close();
        }
    });
    out
}

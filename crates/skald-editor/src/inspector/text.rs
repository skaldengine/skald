//! Eingabefelder für Text. Er gilt erst, wenn man fertig ist: Halbe Namen und halbe Bedingungen stünden sonst im Spiel.
use egui::{Key, TextEdit, Ui, vec2};

/// Eine Zeile. Rückgabe: der neue Text, sobald man das Feld verlässt
pub fn line(ui: &mut Ui, now: &str, same: bool) -> Option<String> {
    field(ui, now, same, false)
}
/// Mehrere Zeilen, das Feld wächst mit
pub fn long(ui: &mut Ui, now: &str, same: bool) -> Option<String> {
    field(ui, now, same, true)
}
fn field(ui: &mut Ui, now: &str, same: bool, many: bool) -> Option<String> {
    let id = ui.scope_id().with("text");
    let old = if same { now } else { "" };
    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| old.into());
    let hint = if same { "" } else { "—" };
    let edit = if many { TextEdit::multiline(&mut t).desired_rows(1) } else { TextEdit::singleline(&mut t) };
    let r = ui.add(edit.hint_text(hint).desired_width(f32::INFINITY).margin(vec2(6.0, 3.0)));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t));
        return None;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    let esc = ui.input(|i| i.key_pressed(Key::Escape));
    (r.lost_focus() && !esc && (t != now || !same)).then_some(t)
}

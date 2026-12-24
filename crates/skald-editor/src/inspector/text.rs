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
    // Verschiedene Werte und nichts getippt: Alle behalten ihren
    (r.lost_focus() && !esc && t != old).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput};
    /// Ein Bild lang mit diesem Text im Feld. `focus`: Wer das Feld danach noch hat
    fn frame(ctx: &Context, now: &str, same: bool, typed: Option<&str>, focus: bool) -> Option<String> {
        let mut out = None;
        let _ = ctx.run_ui(RawInput::default(), |ui| {
            ui.push_id("field", |ui| {
                let (id, before) = (ui.scope_id().with("text"), ui.next_auto_id());
                if let Some(t) = typed {
                    ui.data_mut(|d| d.insert_temp(id, t.to_string()));
                }
                ui.memory_mut(|m| if focus { m.request_focus(before) } else { m.surrender_focus(before) });
                out = line(ui, now, same);
            });
        });
        out
    }
    #[test]
    fn a_look_into_the_field_leaves_different_values_alone() {
        let ctx = Context::default();
        assert_eq!(frame(&ctx, "a", false, None, true), None);
        assert_eq!(frame(&ctx, "a", false, None, true), None);
        assert_eq!(frame(&ctx, "a", false, None, false), None);
        assert_eq!(frame(&ctx, "a", false, None, false), None);
        // Wer etwas tippt, meint alle
        frame(&ctx, "a", false, None, true);
        assert_eq!(frame(&ctx, "a", false, Some("b"), false).as_deref(), Some("b"));
    }
}

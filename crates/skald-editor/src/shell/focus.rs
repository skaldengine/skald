//! Wer in einem Feld schreibt und woanders weitermacht: Der Text gehört noch zu dem, was bis eben gewählt war.
use egui::{Context, Event, RawInput};

/// Wer woanders zu ziehen beginnt, schreibt nicht mehr: Strg+Z meint danach das Gezogene, nicht das Suchfeld. Beim
/// Klicken macht es [`first`]
pub fn let_go(ctx: &Context) {
    let Some(f) = ctx.memory(|m| m.focused()) else { return };
    let from = ctx.input(|i| i.pointer.press_origin().filter(|_| i.pointer.is_decidedly_dragging()));
    let inside = |p| ctx.read_response(f).is_some_and(|r| r.rect.contains(p));
    if from.is_some_and(|p| !inside(p)) {
        ctx.memory_mut(|m| m.surrender_focus(f));
    }
}
/// Vor jedem Bild. Ein Druck neben das Feld nimmt ihm den Fokus und kommt selbst erst ein Bild später an. Sonst hätte der
/// Klick schon etwas anderes gewählt, bevor das Feld seinen Text abgibt, und der Text landete dort. Rückgabe: Es wartet
/// etwas in `later`
pub fn first(ctx: &Context, raw: &mut RawInput, later: &mut Vec<Event>) -> bool {
    if !later.is_empty() {
        // Nur einmal warten: Manche Felder holen sich den Fokus in jedem Bild zurück
        raw.events.splice(0..0, later.drain(..));
        return false;
    }
    // `read_response` nimmt dem Feld selbst den Fokus, wenn im letzten Bild ein Klick daneben ging, etwa der, der es
    // geöffnet hat. Darum nur fragen, wenn wirklich gedrückt wurde
    if !raw.events.iter().any(|e| matches!(e, Event::PointerButton { pressed: true, .. })) {
        return false;
    }
    let Some(f) = ctx.memory(|m| m.focused()) else { return false };
    let Some(field) = ctx.read_response(f).map(|r| r.rect) else { return false };
    let beside = |e: &Event| matches!(e, Event::PointerButton { pos, pressed: true, .. } if !field.contains(*pos));
    let Some(k) = raw.events.iter().position(beside) else { return false };
    *later = raw.events.split_off(k);
    ctx.memory_mut(|m| m.surrender_focus(f));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{PointerButton, Pos2, TextEdit, pos2};
    fn frame(ctx: &Context, raw: RawInput, text: &mut String) {
        let _ = ctx.run_ui(raw, |ui| ui.add(TextEdit::singleline(text)).request_focus());
    }
    fn press(pos: Pos2) -> RawInput {
        let e =
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Default::default() };
        RawInput { events: vec![e], ..Default::default() }
    }
    #[test]
    fn a_press_beside_the_field_waits_for_one_frame() {
        let (ctx, mut text, mut later) = (Context::default(), String::new(), vec![]);
        frame(&ctx, RawInput::default(), &mut text);
        frame(&ctx, RawInput::default(), &mut text);
        let mut raw = press(pos2(5000.0, 5000.0));
        assert!(first(&ctx, &mut raw, &mut later));
        assert!(raw.events.is_empty() && later.len() == 1 && ctx.memory(|m| m.focused()).is_none());
        // Das Feld will den Fokus gleich wieder. Der Druck kommt trotzdem an
        frame(&ctx, raw, &mut text);
        let mut raw = RawInput::default();
        assert!(!first(&ctx, &mut raw, &mut later));
        assert!(raw.events.len() == 1 && later.is_empty());
    }
    /// Ein Knopf öffnet ein Feld: Der Klick auf den Knopf ging daneben, das Feld behält den Fokus trotzdem
    #[test]
    fn a_field_that_a_click_opened_keeps_its_focus() {
        let (ctx, mut text, mut later) = (Context::default(), String::new(), vec![]);
        frame(&ctx, RawInput::default(), &mut text);
        let mut raw = press(pos2(5000.0, 5000.0));
        let Event::PointerButton { pos, button, modifiers, .. } = raw.events[0].clone() else { unreachable!() };
        raw.events.push(Event::PointerButton { pos, button, pressed: false, modifiers });
        frame(&ctx, raw, &mut text);
        assert!(ctx.memory(|m| m.focused()).is_some());
        assert!(!first(&ctx, &mut RawInput::default(), &mut later));
        assert!(ctx.memory(|m| m.focused()).is_some());
    }
}

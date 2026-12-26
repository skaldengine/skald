use egui::{Context, Event, Id, RawInput, Response};

fn held() -> Id {
    Id::unique("text that a field still holds back")
}
pub fn hold(field: &Response) -> bool {
    let has = field.has_focus();
    if has {
        field.ctx.data_mut(|d| d.insert_temp(held(), field.id));
    }
    has
}
pub fn hand_over(ctx: &Context) -> Option<Id> {
    let field = ctx.data(|d| d.get_temp::<Id>(held()))?;
    ctx.data_mut(|d| d.remove::<Id>(held()));
    let open = ctx.memory(|m| m.has_focus(field));
    if open {
        ctx.memory_mut(|m| m.surrender_focus(field));
    }
    open.then_some(field)
}
pub fn let_go(ctx: &Context) {
    let Some(f) = ctx.memory(|m| m.focused()) else { return };
    let from = ctx.input(|i| i.pointer.press_origin().filter(|_| i.pointer.is_decidedly_dragging()));
    let inside = |p| ctx.read_response(f).is_some_and(|r| r.rect.contains(p));
    if from.is_some_and(|p| !inside(p)) {
        ctx.memory_mut(|m| m.surrender_focus(f));
    }
}
pub fn first(ctx: &Context, raw: &mut RawInput, later: &mut Vec<Event>) -> bool {
    if !later.is_empty() {
        raw.events.splice(0..0, later.drain(..));
        return false;
    }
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
        frame(&ctx, raw, &mut text);
        let mut raw = RawInput::default();
        assert!(!first(&ctx, &mut raw, &mut later));
        assert!(raw.events.len() == 1 && later.is_empty());
    }
    #[test]
    fn a_field_gives_its_text_in_the_frame_after_it_was_asked() {
        let (ctx, mut text) = (Context::default(), String::new());
        let mut draw = |focus: bool| {
            let mut lost = false;
            let _ = ctx.run_ui(RawInput::default(), |ui| {
                let r = ui.add(TextEdit::singleline(&mut text));
                if focus {
                    r.request_focus();
                }
                hold(&r);
                lost = r.lost_focus();
            });
            lost
        };
        assert!(!draw(true) && !draw(false));
        assert!(hand_over(&ctx).is_some() && hand_over(&ctx).is_none());
        assert!(draw(false));
        assert!(hand_over(&ctx).is_none());
    }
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

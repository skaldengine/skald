use super::grip::{is_in, shift, stays, takes};
use crate::{
    editor::Cx,
    theme::{self, icons},
};
use egui::{Align2, CursorIcon, DragAndDrop, FontId, Rect, Response, Stroke, StrokeKind, Ui, pos2, vec2};
use skald_screen::Screen;

struct Carried(String);
#[derive(Clone, PartialEq, Debug)]
struct Aim {
    up: String,
    beside: Option<(String, bool)>,
}

fn aim(s: &Screen, own: &str, over: usize, share: f32) -> Option<Aim> {
    let b = &s.blocks[over];
    if is_in(&b.name, own) {
        return None;
    }
    let edge = if takes(s, over, own) { 0.25 } else { 0.5 };
    let beside = if share < edge { Some(false) } else { (share >= 1.0 - edge).then_some(true) };
    let up = b.up.filter(|up| takes(s, *up, own));
    let found = match (beside, up) {
        (Some(after), Some(up)) => Aim { up: s.blocks[up].name.clone(), beside: Some((b.name.clone(), after)) },
        _ if edge < 0.5 => Aim { up: b.name.clone(), beside: None },
        _ => return None,
    };
    (!stays(s, own, &found.up, &found.beside)).then_some(found)
}
pub fn row(ui: &Ui, cx: &mut Cx, s: &Screen, over: usize, r: &Response) {
    let b = &s.blocks[over];
    if b.up.is_some() && r.drag_started() {
        DragAndDrop::set_payload(ui.ctx(), Carried(b.name.clone()));
        cx.ed.screens.go(Some(b.name.clone()));
    }
    let Some(own) = r.dnd_hover_payload::<Carried>() else { return };
    let Some(at) = ui.input(|i| i.pointer.latest_pos()) else { return };
    let found = aim(s, &own.0, over, (at.y - r.rect.top()) / r.rect.height());
    ui.ctx().set_cursor_icon(if found.is_some() { CursorIcon::Grabbing } else { CursorIcon::NotAllowed });
    if r.dnd_release_payload::<Carried>().is_some() {
        if let Some(Aim { up, beside }) = found {
            shift(cx, s, &own.0, &up, beside);
        }
        return;
    }
    let Some(Aim { beside, .. }) = found else { return };
    let (g, line) = (ui.painter(), Stroke::new(2.0, theme::good()));
    let Some((_, after)) = beside else {
        g.rect_stroke(r.rect, 2.0, line, StrokeKind::Inside);
        return;
    };
    let rows = if after { s.below(over).len() } else { 0 };
    let y = r.rect.top() + rows as f32 * r.rect.height();
    let left = r.rect.left() + 8.0 + (b.name.matches('/').count() + 1) as f32 * 12.0;
    g.line_segment([pos2(left, y), pos2(r.rect.right() - 4.0, y)], line);
}
pub fn ghost(ui: &Ui) {
    let Some(own) = DragAndDrop::payload::<Carried>(ui.ctx()) else { return };
    let Some(at) = ui.input(|i| i.pointer.latest_pos()) else { return };
    let g = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, ui.unique_id().with("carried")));
    let text = format!("{}  {}", icons::STACK, own.0.rsplit('/').next().unwrap_or(&own.0));
    let line = g.layout_no_wrap(text, FontId::proportional(12.0), theme::bright());
    let back = Rect::from_min_size(at + vec2(12.0, 8.0), line.size() + vec2(12.0, 6.0));
    g.rect_filled(back, 4.0, theme::raised());
    g.galley(Align2::CENTER_CENTER.align_size_within_rect(line.size(), back).min, line, theme::bright());
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "[[block]]\nname = \"a\"\nkind = \"column\"\n\n[[block]]\nname = \"a/b\"\nkind = \"space\"\n\n\
                        [[block]]\nname = \"a/box\"\nkind = \"row\"\n\n[[block]]\nname = \"a/box/c\"\nkind = \"space\"\n\n\
                        [[block]]\nname = \"a/all\"\nkind = \"list\"\neach = \"things\"\n\n[[block]]\n\
                        name = \"a/all/one\"\nkind = \"space\"\n";
    fn to(own: &str, over: &str, share: f32) -> Option<(String, Option<(String, bool)>)> {
        let s = skald_screen::read("screens/a.toml", TEXT).unwrap();
        aim(&s, own, s.find(over).unwrap(), share).map(|a| (a.up, a.beside))
    }
    #[test]
    fn a_row_of_the_list_goes_before_into_or_behind_another() {
        let beside = |up: &str, name: &str, after| Some((up.to_string(), Some((name.to_string(), after))));
        assert_eq!(to("a/b", "a/box", 0.9), beside("a", "a/box", true));
        assert_eq!(to("a/b", "a/box", 0.5), Some(("a/box".into(), None)));
        assert_eq!(to("a/b", "a/box/c", 0.1), beside("a/box", "a/box/c", false));
        assert_eq!(to("a/box/c", "a/b", 0.4), beside("a", "a/b", false));
        assert_eq!(to("a/box/c", "a", 0.0), Some(("a".into(), None)));
    }
    #[test]
    fn it_never_goes_into_itself_into_a_full_list_or_where_it_stands() {
        assert_eq!((to("a/box", "a/box/c", 0.5), to("a/box", "a/box", 0.5)), (None, None));
        assert_eq!((to("a/b", "a/all/one", 0.2), to("a/b", "a/box", 0.1)), (None, None));
        assert_eq!(to("a/box/c", "a/box", 0.5), None);
    }
}

use crate::{
    action::Action,
    editor::Cx,
    edits::objects::{self, is_object},
    theme::icons,
};
use skald_edit::{Item, Project};

pub const ACTIONS: &[Action] = &[Action::new("edit.paste_child", "Paste as child", "", paste_child)
    .icon(icons::CLIPBOARD_TEXT)
    .menu("Edit")
    .when(|cx| {
        objects::is_objects(&cx.ed.clip) && cx.ed.select.primary().is_some_and(|i| is_object(&cx.ed.docs.p, i))
    })];

pub fn address(cx: &Cx, item: Item) -> Option<String> {
    named(&cx.ed.docs.p, item)
}
pub fn named(p: &Project, item: Item) -> Option<String> {
    if let Some((all, i)) = p.object_at(item) {
        return Some(p.object_address(&all, i));
    }
    p.info(item.thing).map(|i| i.name).filter(|n| !n.is_empty())
}
fn paste_child(cx: &mut Cx) {
    if let Some(parent) = cx.ed.select.primary() {
        objects::paste_below(cx.ed, parent);
    }
}

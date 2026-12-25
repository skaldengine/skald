use super::{Button, is_built, run};
use crate::{action::Action, editor::Cx, theme::icons};
use serde_json::{Map, Value, json};
use skald_edit::{Item, actions::Args};

pub const BUTTONS: &[Button] = &[
    Button::new("object.add", "Empty object").id("make.empty").icon(icons::CUBE_TRANSPARENT).menu("Object"),
    Button::new("object.add", "Empty child")
        .id("make.child")
        .icon(icons::TREE_STRUCTURE)
        .menu("Object")
        .fill(|cx| Some(args([("parent", json!(address(cx, cx.ed.select.primary()?)?))]))),
];
pub const ACTIONS: &[Action] = &[Action::new("edit.paste_child", "Paste as child", "", paste_child)
    .icon(icons::CLIPBOARD_TEXT)
    .menu("Edit")
    .when(|cx| is_built("object.move") && !cx.ed.clip.is_empty() && !cx.ed.select.is_empty())];

pub fn args<const N: usize>(list: [(&str, Value); N]) -> Args {
    Args(list.into_iter().map(|(k, v)| (k.to_string(), v)).collect::<Map<_, _>>())
}
pub fn address(cx: &Cx, item: Item) -> Option<String> {
    cx.ed.docs.p.info(item.thing).map(|i| i.name).filter(|n| !n.is_empty())
}
fn paste_child(cx: &mut Cx) {
    let parent = cx.ed.select.primary().and_then(|i| address(cx, i));
    if let Some(a) = crate::action::find("edit.paste") {
        cx.act(a);
    }
    let new: Vec<String> = cx.ed.select.items().iter().filter_map(|i| address(cx, *i)).collect();
    for name in new {
        if let Err(e) = run(cx, "object.move", &args([("what", json!(name)), ("to", json!(parent))])) {
            return cx.ed.toasts.add(crate::toast::Tone::Bad, format!("{e:#}"));
        }
    }
}

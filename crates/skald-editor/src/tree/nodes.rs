use super::{
    model::{Node, What},
    words::{Words, describe},
};
use crate::{editor::Cx, theme::icons};
use skald_edit::{Info, Item};

pub fn node(cx: &Cx, i: &Info, depth: u16, open: Option<bool>) -> Node {
    let Words { title, icon, more, tint } = describe(i, cx.ed.docs.p.values(i.id));
    let path = format!("#{}", i.id.0);
    Node { what: What::Thing(i.id.into(), false), depth, title, more, icon, tint, path, open }
}
pub fn row_node(cx: &Cx, i: &Info, item: Item, n: usize, depth: u16) -> Node {
    let model = cx.ed.docs.p.get(item, "model").and_then(|m| m.as_str().map(String::from));
    Node {
        what: What::Thing(item, true),
        depth,
        title: format!("{} {n}", model.unwrap_or_else(|| i.label.clone())),
        more: String::new(),
        icon: icons::DOT_OUTLINE,
        tint: None,
        path: String::new(),
        open: None,
    }
}

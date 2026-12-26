mod kind;
mod text;

pub use text::difference;

use egui::{
    Context, Rect, Role,
    accesskit::{Action, Node, NodeId, Toggled, TreeUpdate},
};
use std::collections::HashMap;

const NAMELESS: &str = "(no name)";
const AUTHORS: [&str; 3] = ["agent", "file", "game"];

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub depth: usize,
    pub kind: &'static str,
    pub name: String,
    pub value: Option<String>,
    pub on: Option<bool>,
    pub open: Option<bool>,
    pub level: Option<usize>,
    pub enabled: bool,
    pub visible: bool,
    pub clicks: bool,
    pub by: Option<String>,
    pub was: Option<String>,
    pub rect: Rect,
}
impl Element {
    fn is_frame(&self, inside: Option<&str>) -> bool {
        self.kind == "area" && self.name == NAMELESS && (self.depth == 1 || inside == Some("bar"))
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Elements(pub Vec<Element>);

impl Elements {
    pub fn read(ctx: &Context, tree: Option<&TreeUpdate>) -> Self {
        let Some((t, root)) = tree.and_then(|t| Some((t, t.tree.as_ref()?.root))) else { return Self::default() };
        let seen = ctx.viewport(|v| {
            let all = v.prev_pass.widgets.layers().flat_map(|l| l.1);
            all.map(|w| (w.id.accesskit_id(), w.interact_rect)).collect()
        });
        let mut w = Walk { nodes: t.nodes.iter().map(|(i, n)| (*i, n)).collect(), seen, out: vec![] };
        w.go(root, 0, None);
        Self(w.out)
    }
    pub fn part(&self, name: &str) -> Self {
        let mut out = vec![];
        let mut inside: Option<usize> = None;
        for e in &self.0 {
            if inside.is_some_and(|d| e.depth <= d) {
                inside = None;
            }
            if inside.is_none() && kind::HOLDERS.contains(&e.kind) && e.name == name {
                inside = Some(e.depth);
            }
            if let Some(d) = inside {
                out.push(Element { depth: e.depth - d, ..e.clone() });
            }
        }
        Self(out)
    }
    pub fn all(&self, name: &str, kind: Option<&str>) -> Vec<&Element> {
        let exact = self.which(kind, |n| n == name);
        if exact.is_empty() { self.which(kind, |n| n.contains(name)) } else { exact }
    }
    fn which(&self, kind: Option<&str>, f: impl Fn(&str) -> bool) -> Vec<&Element> {
        self.0.iter().filter(|e| kind.is_none_or(|k| k == e.kind) && f(&e.name)).collect()
    }
    pub fn renamed(mut self, from: &str, to: &str) -> Self {
        for t in self.0.iter_mut().flat_map(|e| [Some(&mut e.name), e.value.as_mut()]).flatten() {
            if !from.is_empty() && t.contains(from) {
                *t = t.replace(from, to).replace('\\', "/");
            }
        }
        self
    }
}

struct Walk<'a> {
    nodes: HashMap<NodeId, &'a Node>,
    seen: HashMap<NodeId, Rect>,
    out: Vec<Element>,
}
impl Walk<'_> {
    fn go(&mut self, id: NodeId, depth: usize, inside: Option<&'static str>) {
        let Some(n) = self.nodes.get(&id).copied() else { return };
        let e = self.element(id, n, depth).filter(|e| !e.is_frame(inside));
        let (below, kind) = (depth + e.is_some() as usize, e.as_ref().map(|e| e.kind).or(inside));
        self.out.extend(e);
        n.children().iter().for_each(|c| self.go(*c, below, kind));
    }
    fn element(&self, id: NodeId, n: &Node, depth: usize) -> Option<Element> {
        let clicks = n.supports_action(Action::Click);
        let kind = kind::of(n.role(), clicks)?;
        let mut name = self.name(n);
        if name.is_empty() {
            let bare = kind::HOLDERS.contains(&kind) && !kind::ALWAYS.contains(&kind);
            if bare || kind == "text" && !clicks {
                return None;
            }
            if !kind::HOLDERS.contains(&kind) {
                name = NAMELESS.into();
            }
        }
        let empty = ["field", "choice", "page"].contains(&kind);
        let own = n.value().filter(|_| n.role() != Role::Label).map(text::short);
        let own = own.filter(|v| empty || !v.is_empty());
        let rect = self.seen.get(&id).copied().unwrap_or(Rect::NOTHING);
        let by = n.class_name().filter(|c| AUTHORS.contains(c));
        Some(Element {
            depth,
            kind,
            name,
            value: own.or_else(|| n.numeric_value().map(|v| format!("{}", v as f32))),
            on: n.toggled().map(|t| t == Toggled::True),
            open: n.is_expanded(),
            level: n.level(),
            enabled: !n.is_disabled(),
            visible: rect.is_positive() || kind::HOLDERS.contains(&kind),
            clicks,
            by: by.map(String::from),
            was: by.and(n.description()).map(text::short),
            rect,
        })
    }
    fn name(&self, n: &Node) -> String {
        let own =
            |n: &Node| text::short(n.label().or(n.value().filter(|_| n.role() == Role::Label)).unwrap_or_default());
        let mut name = own(n);
        if name.is_empty() {
            let all = n.labelled_by().iter().filter_map(|i| self.nodes.get(i)).map(|n| own(n));
            name = all.collect::<Vec<_>>().join(" ");
        }
        if name.is_empty() { text::short(n.placeholder().unwrap_or_default()) } else { name }
    }
}

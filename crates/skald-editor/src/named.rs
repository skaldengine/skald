use egui::{
    Response, Role, Ui,
    accesskit::{Node, Rect, Toggled},
};
use skald_edit::actions::Author;

pub trait Named {
    fn node(&self, f: impl FnOnce(&mut Node)) -> &Self;

    fn named(&self, role: Role, name: &str) -> &Self {
        self.node(|n| {
            n.set_role(role);
            match role {
                _ if name.is_empty() => {}
                Role::Label => n.set_value(name),
                _ => n.set_label(name),
            }
        })
    }
    fn says(&self, text: &str) -> &Self {
        self.named(Role::Label, text)
    }
    fn on(&self, on: bool) -> &Self {
        self.node(|n| n.set_toggled(if on { Toggled::True } else { Toggled::False }))
    }
    fn holds(&self, value: &str) -> &Self {
        self.node(|n| n.set_value(value))
    }
    fn unfolds(&self, open: bool) -> &Self {
        self.node(|n| n.set_expanded(open))
    }
    fn level(&self, level: usize) -> &Self {
        self.node(|n| n.set_level(level))
    }
    fn by(&self, author: &Author) -> &Self {
        self.node(|n| n.set_class_name(crate::review::who(author)))
    }
    fn was(&self, value: &str) -> &Self {
        self.node(|n| n.set_description(value))
    }
}
impl Named for Response {
    fn node(&self, f: impl FnOnce(&mut Node)) -> &Self {
        self.ctx.accesskit_node_builder(self.id, |n| {
            let (a, b) = (self.rect.min, self.rect.max);
            n.set_bounds(Rect { x0: a.x.into(), y0: a.y.into(), x1: b.x.into(), y1: b.y.into() });
            if !self.enabled() {
                n.set_disabled();
            }
            f(n);
        });
        self
    }
}
impl Named for Ui {
    fn node(&self, f: impl FnOnce(&mut Node)) -> &Self {
        self.ctx().accesskit_node_builder(self.unique_id(), f);
        self
    }
}

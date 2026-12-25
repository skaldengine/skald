//! Die Felder des gewählten Knotens: Name, je Eingang eine Zahl oder woher er kommt, und was er sonst noch hat.
use super::{
    edit, joined,
    kinds::{Base, In, Ty},
    remove, rename, step,
    write::{Node, link},
};
use crate::{
    editor::Cx,
    inspector::{form::Change, hints::Hint, schema::Field, value},
    theme::{self, icons, widgets},
};
use egui::{ComboBox, RichText, ScrollArea, TextEdit, Ui};
use serde_json::json;
use skald_edit::Value;

#[derive(Default)]
pub struct Fields {
    /// Knoten und Name, solange jemand ihn schreibt
    name: (String, String),
}
impl Fields {
    /// Rückgabe: Der Knoten heißt jetzt so
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, (name, all): (&str, &[Node]), n: &Node) -> Option<String> {
        let mut new = None;
        if self.name.0 != n.name {
            self.name = (n.name.clone(), n.name.clone());
        }
        ui.horizontal(|ui| {
            ui.label(theme::icon(n.kind.icon).color(theme::WEAK));
            let w = ui.available_width() - 34.0;
            let r = ui.add(TextEdit::singleline(&mut self.name.1).desired_width(w));
            if r.lost_focus() && self.name.1 != n.name {
                if rename(cx, name, &n.name, &self.name.1) {
                    new = Some(self.name.1.trim().replace([' ', '-'], "_"));
                }
                self.name = Default::default();
            }
            if !n.kind.is_end() && widgets::mini(ui, icons::TRASH, "Delete it, with its lines").clicked() {
                remove(cx, name, &n.name);
            }
        });
        ui.label(RichText::new(n.kind.help).size(11.5).color(theme::WEAK));
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).id_salt(&n.name).show(ui, |ui| {
            for i in n.kind.ins {
                ui.push_id(i.key, |ui| input(ui, cx, (name, all), n, i));
            }
            for (key, hint, help) in n.kind.more {
                let start = match *key {
                    "note" => json!(""),
                    "op" => json!("add"),
                    "to" => json!(1),
                    "value" if n.kind.id == "color" => json!([1, 1, 1]),
                    _ => json!(0),
                };
                title(ui, key, help);
                let now = n.v.get(*key).cloned().unwrap_or(start);
                ui.push_id(key, |ui| constant(ui, cx, name, n, (key, *hint), now));
            }
            ui.add_space(12.0);
        });
        new
    }
}
fn title(ui: &mut Ui, key: &str, help: &str) {
    let r = ui.label(RichText::new(key).size(11.0).color(theme::FAINT));
    if !help.is_empty() {
        r.on_hover_text(help);
    }
}
/// Woher er kommt, und wenn von nirgends, seine Zahl
fn input(ui: &mut Ui, cx: &mut Cx, (name, all): (&str, &[Node]), n: &Node, i: &In) {
    title(ui, i.key, i.help);
    let now = n.v.get(i.key);
    let from =
        now.and_then(link).map(|(node, out)| if out.is_empty() { node.to_string() } else { format!("{node}.{out}") });
    // Was ohne Angabe gilt. Ist es eine Zahl, steht sie gleich darunter
    let rest = match i.base {
        Base::Code(_, t) => Some(t),
        Base::Material => Some("as the material says"),
        Base::Number(_) => None,
    };
    let own = if i.ty == Ty::Three { "a colour of its own" } else { "a number of its own" };
    let shown = from.as_deref().unwrap_or(rest.filter(|_| now.is_none()).unwrap_or(own));
    let mut to: Option<Value> = None;
    let b = ComboBox::from_id_salt("from").width(ui.available_width() - 8.0).icon(widgets::caret).height(320.0);
    let list = b.selected_text(shown).show_ui(ui, |ui| {
        if let Some(rest) = rest
            && ui.selectable_label(now.is_none(), rest).clicked()
        {
            to = Some(Value::Null);
        }
        if !matches!(i.base, Base::Code(..)) && ui.selectable_label(shown == own, own).clicked() {
            let x = if let Base::Number(x) = i.base { x } else { 0.5 };
            to = Some(if i.ty == Ty::Three { json!([x, x, x]) } else { json!(x) });
        }
        for o in all.iter().filter(|o| o.name != n.name) {
            for (k, (out, _)) in o.kind.outs.iter().enumerate() {
                let text = if out.is_empty() { o.name.clone() } else { format!("{}.{out}", o.name) };
                let on = from.as_deref() == Some(text.as_str()) || k == 0 && from.as_deref() == Some(o.name.as_str());
                if ui.selectable_label(on, text.as_str()).clicked() {
                    to = Some(joined(&o.name, if k == 0 { "" } else { *out }));
                }
            }
        }
    });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, "Where the value comes from");
    if let Some(v) = to {
        edit(cx, name, &format!("Set {} of {}", i.key, n.name), |p| match v.is_null() {
            true => p.unset(n.id, i.key),
            false => p.set(n.id, i.key, v),
        });
        return;
    }
    let shown = match (now, i.base) {
        (Some(v), _) if from.is_none() => v.clone(),
        (None, Base::Number(x)) if i.ty == Ty::Three => json!([x, x, x]),
        (None, Base::Number(x)) => json!(x),
        _ => return,
    };
    constant(ui, cx, name, n, (i.key, i.hint), shown);
}
fn constant(ui: &mut Ui, cx: &mut Cx, name: &str, n: &Node, (key, hint): (&str, Hint), now: Value) {
    let f = Field {
        path: key.into(),
        title: key.into(),
        section: "",
        part: None,
        default: Value::Null,
        shown: Value::Null,
        help: "",
        hint,
    };
    let v = match value::ui(ui, cx, &[n.id.into()], &f, &[now]) {
        Some(Change::All(v)) => v,
        Some(Change::Each(mut v)) if !v.is_empty() => v.remove(0),
        _ => return,
    };
    let ctx = ui.ctx().clone();
    step(cx, &ctx, name, &format!("Set {key} of {}", n.name), |p| p.set(n.id, key, v));
}

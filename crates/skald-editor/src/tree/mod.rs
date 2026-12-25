//! Der Szenenbaum: alle Dinge der Szene in Ordnern, mit Suche, Mehrfachauswahl, Auge und Schloss.
mod filter;
mod model;
mod nodes;
mod objects;
mod row;
mod words;

pub use words::{Words, bright, describe};

use crate::named::Named;
use crate::{
    action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    shell::menu,
    theme::{ROW, icons, widgets},
};
use egui::{Key, Modifiers, ScrollArea, Ui};
use model::{Model, Node, Sort, What};
use serde_json::{Value, json};
use skald_edit::{Info, Item, ThingId};

pub const PANEL: PanelInfo = PanelInfo {
    id: "outline",
    title: "Outline",
    icon: icons::TREE_STRUCTURE,
    help: "Everything in the scene, in folders",
    home: Home::Left,
    actions: &[],
    make: || Box::new(Tree::default()),
};

#[derive(Default)]
struct Tree {
    model: Model,
    objects: objects::Tree,
    /// Hier begann die Auswahl mit Umschalt
    anchor: Option<Item>,
    /// Auswahl, zu der schon gescrollt wurde
    seen: u64,
}
/// Was beim Ziehen an der Maus hängt
#[derive(Clone)]
pub struct Dragged(pub Vec<ThingId>);

impl Panel for Tree {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!({ "open": self.model.open, "shut": self.model.shut, "sort": self.model.sort, "objects": self.objects.state() })
    }
    fn restore(&mut self, v: &Value) {
        self.model.open = serde_json::from_value(v["open"].clone()).unwrap_or_default();
        self.model.shut = serde_json::from_value(v["shut"].clone()).unwrap_or_default();
        self.model.sort = serde_json::from_value(v["sort"].clone()).unwrap_or_default();
        self.objects.restore(serde_json::from_value(v["objects"].clone()).unwrap_or_default());
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let all = objects::of(cx);
        egui::Frame::new().inner_margin(egui::Margin { left: 6, right: 6, top: 6, bottom: 4 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.scope(|ui| {
                    ui.set_width(ui.available_width() - if all.is_some() { 62.0 } else { 92.0 });
                    widgets::search(ui, &mut self.model.search, "Name, model, tag, kind:light …");
                });
                ui.spacing_mut().item_spacing.x = 2.0;
                if all.is_some() {
                    self.objects.filter(ui, cx, &mut self.model.search);
                    return self.objects.folding(ui);
                }
                filter::menu(ui, cx, &mut self.model.search);
                self.sorting(ui);
                self.folding(ui, cx);
            });
        });
        if cx.ed.docs.inside.is_some() {
            egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 6, top: 0, bottom: 4 }).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| crate::inside::crumbs(ui, cx));
            });
        }
        if let Some(all) = all {
            return self.objects.ui(ui, cx, &all, &self.model.search);
        }
        self.model.refresh(cx);
        if self.model.nodes.is_empty() {
            let (t, m) = if self.model.search.is_empty() {
                ("The scene is empty", "Drag something in from the library, or press Ctrl+P")
            } else {
                ("Nothing found", "Clear the search to see everything")
            };
            widgets::empty(ui, icons::TREE_STRUCTURE, t, m);
            return;
        }
        self.keys(ui, cx);
        self.list(ui, cx);
    }
}
impl Tree {
    fn sorting(&mut self, ui: &mut Ui) {
        let b = ui.menu_button(crate::theme::icon(icons::SORT_ASCENDING), |ui| {
            for (s, t) in [(Sort::Groups, "By group"), (Sort::Files, "By file"), (Sort::Kinds, "By kind")] {
                if ui.selectable_label(self.model.sort == s, t).clicked() {
                    self.model.sort = s;
                    ui.close();
                }
            }
        });
        b.response.named(egui::Role::Button, "How the outline is ordered");
        b.response.on_hover_text("How the outline is ordered");
    }
    /// Alles zuklappen. Ist schon alles zu, alles auf
    fn folding(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let shut = self.model.all_shut();
        let (icon, text) = if shut {
            (icons::ARROWS_OUT_LINE_VERTICAL, "Unfold all folders")
        } else {
            (icons::ARROWS_IN_LINE_VERTICAL, "Fold all folders")
        };
        if widgets::tool(ui, true, false, crate::theme::icon(icon), text, 26.0).clicked() {
            self.model.fold_all(!shut);
            self.model.refresh(cx);
        }
    }
    fn list(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let n = self.model.nodes.len();
        let jump = (cx.ed.select.revision() != self.seen).then(|| cx.ed.select.primary()).flatten();
        self.seen = cx.ed.select.revision();
        let to = jump.and_then(|i| self.model.reveal(cx, i));
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = ScrollArea::vertical().auto_shrink(false).id_salt("outline");
        if let Some(k) = to {
            let id = ui.make_persistent_id("top");
            let top: [f32; 2] = ui.data(|d| d.get_temp(id)).unwrap_or([0.0, 1e9]);
            let y = k as f32 * ROW;
            if y < top[0] || y > top[1] - 2.0 * ROW {
                area = area.vertical_scroll_offset((y - (top[1] - top[0]).min(600.0) * 0.4).max(0.0));
            }
        }
        let mut act = None;
        let out = area.show_rows(ui, ROW, n, |ui, range| {
            for k in range {
                let r = row::ui(ui, cx, &self.model.nodes[k], k);
                act = r.map(|a| (k, a)).or(act.take());
            }
        });
        let id = ui.make_persistent_id("top");
        let top = out.state.clamped_offset().y;
        ui.data_mut(|d| d.insert_temp(id, [top, top + out.inner_rect.height()]));
        if let Some((k, a)) = act {
            self.act(ui, cx, k, a);
        }
        // Leere Fläche darunter: Auswahl aufheben
        let used = out.inner_rect.with_max_y(out.inner_rect.top() + n as f32 * ROW - top);
        let rest = out.inner_rect.with_min_y(used.bottom().min(out.inner_rect.bottom()));
        if rest.height() > 1.0 {
            let r = ui.interact(rest, ui.scope_id().with("rest"), egui::Sense::click());
            r.named(egui::Role::Canvas, "Free space below");
            if r.clicked() {
                cx.ed.select.clear();
            }
            r.context_menu(|ui| actions(ui, cx, &["edit.paste", "edit.all", "edit.show"]));
        }
    }
    fn act(&mut self, ui: &Ui, cx: &mut Cx, k: usize, a: row::Act) {
        let node = self.model.nodes[k].clone();
        match (a, &node.what) {
            (row::Act::Fold, _) => self.model.fold(&node.path),
            (row::Act::Click, What::Folder) => {
                let all = self.model.inside(&node.path);
                if ui.input(|i| i.modifiers.command) { cx.ed.select.add(all) } else { cx.ed.select.set(all) }
            }
            (row::Act::Click, What::Thing(i, _)) => self.click(ui, cx, *i),
            (row::Act::Focus, _) => cx.ed.run("view.focus"),
            (row::Act::Drop(ids), What::Folder) if self.model.sort == Sort::Groups => {
                let g = node.path.clone();
                cx.ed.edit(&format!("Move into {g}"), |p| p.set_group(&ids, &g));
            }
            (row::Act::Drop(ids), What::Folder) if self.model.sort == Sort::Files => {
                let f = node.path.clone();
                cx.ed.edit(&format!("Move into {f}"), |p| p.move_to(&ids, &f, None));
            }
            (row::Act::Drop(ids), What::Thing(i, _)) => {
                let Some(x) = cx.ed.docs.p.info(i.thing) else { return };
                cx.ed.edit("Reorder", |p| {
                    p.set_group(&ids, &x.group)?;
                    p.move_to(&ids, &x.file, Some(x.id))
                });
            }
            _ => {}
        }
        self.seen = cx.ed.select.revision();
    }
    fn click(&mut self, ui: &Ui, cx: &mut Cx, i: Item) {
        let m = ui.input(|i| i.modifiers);
        if m.shift
            && let Some(r) = self.anchor.and_then(|a| self.model.between(a, i))
        {
            if m.command {
                cx.ed.select.add(r)
            } else {
                cx.ed.select.set(r)
            }
            return;
        }
        cx.ed.select.click(Some(i), m.command);
        self.anchor = Some(i);
    }
    /// Mit den Pfeilen durch die Liste, solange die Maus darüber steht
    fn keys(&mut self, ui: &Ui, cx: &mut Cx) {
        if !ui.ui_contains_pointer() || ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        let by = ui.input_mut(|i| {
            i.count_and_consume_key(Modifiers::NONE, Key::ArrowDown) as i32
                - i.count_and_consume_key(Modifiers::NONE, Key::ArrowUp) as i32
        });
        let at = cx.ed.select.primary().and_then(|i| self.model.position(i));
        if by != 0
            && let Some(i) = self.model.step(at, by)
        {
            cx.ed.select.only(i);
            self.anchor = Some(i);
            self.seen = 0;
        }
    }
}
fn seen<'a>(cx: &'a Cx, info: &'a Info) -> filter::Seen<'a> {
    filter::Seen {
        info,
        values: cx.ed.docs.p.values(info.id),
        selected: cx.ed.select.items().iter().any(|i| i.thing == info.id),
        hidden: cx.ed.select.hidden.contains(&info.id),
        locked: cx.ed.select.locked.contains(&info.id),
        agent: cx.ed.review.has(info.id),
    }
}
/// Einige Befehle als Kontextmenü
pub fn actions(ui: &mut Ui, cx: &mut Cx, ids: &[&str]) {
    ui.set_min_width(220.0);
    for id in ids {
        match action::find(id) {
            Some(a) => menu::item(ui, cx, a),
            None => drop(ui.separator()),
        }
    }
}
impl Node {
    pub fn item(&self) -> Option<Item> {
        if let What::Thing(i, _) = self.what { Some(i) } else { None }
    }
}

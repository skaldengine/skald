mod aim;
mod lines;
mod live;
mod row;
mod search;

use super::{actions, nodes, row as plain};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, ROW, icons, widgets},
};
use aim::Aim;
use egui::{Key, Modifiers, ScrollArea, Sense, Ui};
use lines::{Line, Lines, What};
use skald_edit::{Item, Objects};
use std::{collections::BTreeSet, sync::Arc};

#[derive(Default)]
pub struct Tree {
    lines: Lines,
    anchor: Option<Item>,
    seen: u64,
}

pub fn of(cx: &Cx) -> Option<Arc<Objects>> {
    cx.ed.docs.p.objects(&cx.ed.stage_file()).filter(|all| !all.is_old() && !all.is_empty())
}

impl Tree {
    pub fn state(&self) -> &BTreeSet<String> {
        &self.lines.turned
    }
    pub fn restore(&mut self, turned: BTreeSet<String>) {
        self.lines.turned = turned;
        self.lines.turns += 1;
    }
    pub fn filter(&self, ui: &mut Ui, cx: &mut Cx, search: &mut String) {
        search::menu(ui, cx, search);
    }
    pub fn folding(&mut self, ui: &mut Ui) {
        let shut = self.lines.is_shut();
        let (icon, text) = match shut {
            true => (icons::ARROWS_OUT_LINE_VERTICAL, "Unfold all objects"),
            false => (icons::ARROWS_IN_LINE_VERTICAL, "Fold all objects"),
        };
        if widgets::tool(ui, true, false, theme::icon(icon), text, 26.0).clicked() {
            self.lines.fold_all(!shut);
        }
    }
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, all: &Arc<Objects>, text: &str) {
        self.lines.refresh(cx, all, text);
        if self.lines.list.is_empty() {
            return widgets::empty(ui, icons::TREE_STRUCTURE, "Nothing found", "Clear the search to see everything");
        }
        self.keys(ui, cx);
        self.list(ui, cx, all, text);
    }
    fn list(&mut self, ui: &mut Ui, cx: &mut Cx, all: &Arc<Objects>, text: &str) {
        let mut area = ScrollArea::vertical().auto_shrink(false).id_salt("objects");
        let id = ui.make_persistent_id("top of the objects");
        if let Some(k) = self.jump(cx, all, text) {
            let [from, to]: [f32; 2] = ui.data(|d| d.get_temp(id)).unwrap_or([0.0, 1e9]);
            let y = k as f32 * ROW;
            if y < from || y > to - 2.0 * ROW {
                area = area.vertical_scroll_offset((y - (to - from).min(600.0) * 0.4).max(0.0));
            }
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let n = self.lines.list.len();
        let mut act = None;
        let out = area.show_rows(ui, ROW, n, |ui, range| {
            for k in range {
                let line = self.lines.list[k];
                let new = self.line(ui, cx, all, &line, k);
                act = new.map(|a| (line, a)).or(act.take());
            }
        });
        let top = out.state.clamped_offset().y;
        ui.data_mut(|d| d.insert_temp(id, [top, top + out.inner_rect.height()]));
        if let Some((line, act)) = act {
            self.act(ui, cx, &line, act);
        }
        let end = (out.inner_rect.top() + n as f32 * ROW - top).min(out.inner_rect.bottom());
        let rest = out.inner_rect.with_min_y(end);
        if rest.height() < 1.0 {
            return;
        }
        let r = ui.interact(rest, ui.scope_id().with("rest"), Sense::click());
        r.named(egui::Role::Canvas, "Free space below");
        if r.clicked() {
            cx.ed.select.clear();
        }
        r.context_menu(|ui| actions(ui, cx, &["make.empty", "edit.paste", "edit.all", "edit.show"]));
        if let Some(row::Act::Put(held, aim)) = row::dropped(ui, rest, |_, _| Some(Aim::End)) {
            aim::put(cx, held, aim, ui.input(|i| i.modifiers.alt));
        }
    }
    fn line(&self, ui: &mut Ui, cx: &mut Cx, all: &Objects, line: &Line, k: usize) -> Option<row::Act> {
        let node = match line.what {
            What::Object(i) => return row::ui(ui, cx, all, i, line, k),
            What::Made => return row::made(ui, line, k),
            What::Live(id) => {
                row::running(ui, cx, id, line, k);
                return None;
            }
            What::Around(n) => nodes::node(cx, self.lines.around.get(n)?, line.depth, line.open),
            What::Row(item, n) => {
                let info = self.lines.around.iter().find(|i| i.id == item.thing)?;
                nodes::row_node(cx, info, item, n as usize, line.depth)
            }
        };
        match plain::ui(ui, cx, &node, k)? {
            plain::Act::Fold => Some(row::Act::Fold),
            plain::Act::Click => Some(row::Act::Click),
            plain::Act::Focus => Some(row::Act::Focus),
            plain::Act::Drop(_) => None,
        }
    }
    fn jump(&mut self, cx: &mut Cx, all: &Arc<Objects>, text: &str) -> Option<usize> {
        let now = cx.ed.select.revision();
        if std::mem::replace(&mut self.seen, now) == now {
            return None;
        }
        let item = cx.ed.select.primary()?;
        if let Some(i) = cx.ed.docs.p.object_at(item).map(|f| f.1).filter(|_| self.lines.position(cx, item).is_none())
            && self.lines.open_to(i)
        {
            self.lines.refresh(cx, all, text);
        }
        self.lines.position(cx, item)
    }
    fn act(&mut self, ui: &Ui, cx: &mut Cx, line: &Line, act: row::Act) {
        let item = self.lines.item(cx, line);
        match (act, item) {
            (row::Act::Fold, _) => self.lines.fold(line),
            (row::Act::Click, Some(item)) => {
                self.click(ui, cx, item);
                self.seen = cx.ed.select.revision();
            }
            (row::Act::Focus, _) => cx.ed.run("view.focus"),
            (row::Act::Put(held, aim), _) => aim::put(cx, held, aim, ui.input(|i| i.modifiers.alt)),
            _ => {}
        }
    }
    fn click(&mut self, ui: &Ui, cx: &mut Cx, item: Item) {
        let keys = ui.input(|i| i.modifiers);
        let range = self.anchor.filter(|_| keys.shift).and_then(|a| self.between(cx, a, item));
        match range {
            Some(all) if keys.command => cx.ed.select.add(all),
            Some(all) => cx.ed.select.set(all),
            None => {
                cx.ed.select.click(Some(item), keys.command);
                self.anchor = Some(item);
            }
        }
    }
    fn between(&self, cx: &Cx, a: Item, b: Item) -> Option<Vec<Item>> {
        let (a, b) = (self.lines.position(cx, a)?, self.lines.position(cx, b)?);
        let range = &self.lines.list[a.min(b)..=a.max(b)];
        let mut all: Vec<Item> = range.iter().filter_map(|l| self.lines.item(cx, l)).collect();
        if a > b {
            all.reverse();
        }
        Some(all)
    }
    fn keys(&mut self, ui: &Ui, cx: &mut Cx) {
        if !ui.ui_contains_pointer() || ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        let count = |key: Key| ui.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key)) as i32;
        let (by, side) = (count(Key::ArrowDown) - count(Key::ArrowUp), count(Key::ArrowRight) - count(Key::ArrowLeft));
        let at = cx.ed.select.primary().and_then(|i| self.lines.position(cx, i));
        if let Some(line) = at.map(|k| self.lines.list[k]).filter(|l| side != 0 && l.open == Some(side < 0)) {
            self.lines.fold(&line);
        }
        if by == 0 {
            return;
        }
        let last = self.lines.list.len() as i32 - 1;
        let mut to = at.map_or(0, |k| (k as i32 + by).clamp(0, last));
        while let Some(line) = self.lines.list.get(to as usize) {
            if let Some(item) = self.lines.item(cx, line) {
                cx.ed.select.only(item);
                self.anchor = Some(item);
                self.seen = 0;
                return;
            }
            to += by.signum();
            if to < 0 {
                return;
            }
        }
    }
}

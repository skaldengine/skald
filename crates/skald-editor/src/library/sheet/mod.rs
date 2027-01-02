mod view;

use super::{
    cards::{join, last, parent},
    deed,
};
use crate::{editor::Cx, question::shade_at, theme};
use egui::{Align2, Context, Frame, Id, Key, Margin, Modifiers, Order, Stroke, vec2};
use skald_edit::{Plan, Shelf};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_millis(250);
const SLOW: Duration = Duration::from_millis(30);

#[derive(Clone, PartialEq, Debug)]
pub enum Way {
    Rename,
    Move(String),
    Delete,
}
type Seen = (u64, u64, String, String);

pub struct Sheet {
    way: Way,
    files: Vec<String>,
    title: String,
    kind: &'static str,
    base: String,
    end: String,
    was: String,
    text: String,
    nested: bool,
    others: Vec<String>,
    instead: String,
    plan: Plan,
    ticks: BTreeMap<usize, bool>,
    seen: Option<Seen>,
    typed: Option<Instant>,
    took: Duration,
    error: String,
    fresh: bool,
}
impl Sheet {
    pub fn new(cx: &Cx, way: Way, files: Vec<String>) -> Self {
        let (p, index) = (&cx.ed.docs.p, &cx.ed.library.desk.index);
        let there = |f: &str| p.has(f) || index.has(f);
        let split = |f: &str| {
            let shelf = Shelf::of(f)?;
            let (name, end) = shelf.split(f, there)?;
            Some((shelf, name.to_string(), end.to_string()))
        };
        let only = if let [one] = &files[..] { one.clone() } else { String::new() };
        let folder = index.folder(&only).is_some() && !only.is_empty();
        let (kind, was, base, end, nested) = match split(&only).filter(|_| !folder) {
            Some((shelf, name, end)) => (shelf.title, name, shelf.dir.to_string(), end, shelf.nested),
            None => {
                let name = last(&only);
                let dot = name.rfind('.').filter(|n| *n > 0 && !folder).unwrap_or(name.len());
                let kind = if folder { "folder" } else { "file" };
                (kind, name[..dot].to_string(), parent(&only).to_string(), name[dot..].to_string(), true)
            }
        };
        let what = match kind {
            _ if only.is_empty() => format!("{} files", files.len()),
            "file" => format!("the file {}", last(&only)),
            _ => format!("the {kind} {was}"),
        };
        let title = match &way {
            Way::Rename => format!("Rename {what}"),
            Way::Move(dir) if dir.is_empty() => format!("Move {what} to the top folder"),
            Way::Move(dir) => format!("Move {what} to {dir}"),
            Way::Delete => format!("Delete {what}"),
        };
        let mut others = vec![];
        if way == Way::Delete && !folder && Shelf::named(&base).is_some_and(|s| s.title == kind) {
            let inside = format!("{base}/");
            let rows = index.all.values().flat_map(|f| &f.files).filter(|r| r.path.starts_with(&inside));
            others = rows.filter_map(|r| Some(split(&r.path)?.1)).filter(|n| *n != was).collect();
            others.sort();
            others.dedup();
        }
        Self {
            way,
            files,
            title,
            kind,
            base,
            end,
            text: was.clone(),
            was,
            nested,
            others,
            instead: String::new(),
            plan: Plan::default(),
            ticks: BTreeMap::new(),
            seen: None,
            typed: None,
            took: Duration::ZERO,
            error: String::new(),
            fresh: true,
        }
    }
    fn is_same(&self) -> bool {
        self.way == Way::Rename && self.text.trim() == self.was
    }
    fn look(&mut self, cx: &Cx, now: bool) -> bool {
        let p = &cx.ed.docs.p;
        let round = cx.ed.library.desk.index.round;
        let new = (p.revision(), round, self.text.trim().to_string(), self.instead.clone());
        if self.seen.as_ref() == Some(&new) {
            return true;
        }
        if !now && self.took > SLOW && self.typed.is_some_and(|t| t.elapsed() < PATIENCE) {
            return false;
        }
        let begin = Instant::now();
        let plan = match &self.way {
            Way::Rename => {
                let more = if self.is_same() { "_2" } else { "" };
                let to = join(&self.base, &format!("{}{more}{}", new.2, self.end));
                p.plan_move(&[(self.files[0].clone(), to)])
            }
            Way::Move(dir) => {
                let to = |f: &String| (f.clone(), join(dir, last(f)));
                p.plan_move(&self.files.iter().map(to).collect::<Vec<_>>())
            }
            Way::Delete => p.plan_delete(&self.files, Some(self.instead.as_str()).filter(|i| !i.is_empty())),
        };
        let kept = self.seen.as_ref().is_some_and(|s| s.0 == new.0 && s.3 == new.3);
        if !kept || plan.places.len() != self.plan.places.len() {
            self.ticks.clear();
        }
        self.plan = plan;
        for (nr, on) in &self.ticks {
            self.plan.places[*nr].on = *on;
        }
        (self.took, self.seen) = (begin.elapsed(), Some(new));
        true
    }
    fn wrong(&self) -> Option<String> {
        if self.way == Way::Rename && self.text.trim().is_empty() {
            return Some("The name is empty".into());
        }
        if self.way == Way::Delete && self.kind == "scene" && self.others.is_empty() {
            return Some("This is the only scene of the game, make another first".into());
        }
        (!self.plan.refusals.is_empty()).then(|| self.plan.refusals.join("\n"))
    }
    fn is_ready(&self) -> bool {
        self.wrong().is_none() && !self.is_same()
    }
}

pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut s) = cx.ed.library.desk.sheet.take() else { return };
    if cx.ed.play.on() {
        return;
    }
    if !s.look(cx, false) {
        ctx.request_repaint_after(PATIENCE);
    }
    let mut hit = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)).then_some(false);
    shade_at(ctx, "files shade", Order::Middle);
    let area = egui::Area::new(Id::unique("names of files")).order(Order::Foreground);
    area.anchor(Align2::CENTER_TOP, vec2(0.0, 90.0)).show(ctx, |ui| {
        crate::named::Named::named(&*ui, egui::Role::Dialog, "Names");
        let f = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(18)).show(ui, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.0).min(600.0));
            hit = hit.or(s.show(ui));
        });
    });
    if hit == Some(false) {
        return;
    }
    if hit == Some(true) && s.look(cx, true) && s.is_ready() {
        match deed::run(cx, &s.plan) {
            Ok(()) => return,
            Err(e) => s.error = format!("{e:#}"),
        }
    }
    cx.ed.library.desk.sheet = Some(s);
}

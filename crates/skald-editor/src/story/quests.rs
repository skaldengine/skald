//! Seite „Quests“: Schritte als Graph, daneben die Felder des gewählten.
use super::{bar, choose, file_name, halves, live, quest};
use crate::{
    editor::Cx,
    graph,
    inspector::form,
    theme::{self, icons, widgets},
};
use egui::{Align, Layout, RichText, ScrollArea, Ui, UiBuilder};
use skald_edit::json;

pub fn create(cx: &mut Cx, name: &str) {
    let title = name.trim().to_string();
    let Some(name) = file_name(name) else { return };
    let file = format!("quests/{name}.toml");
    let done = cx.ed.edit("New quest", |p| {
        p.create(&file)?;
        let root = p.root(&file).unwrap();
        p.set(root, "title", json!(title))?;
        p.add_table(&file, "step", true, json!({ "id": "first", "text": "What the player has to do" }))
    });
    if done.is_some() {
        cx.ed.open_story(&file);
        cx.ed.story.quest.pick = Some("first".into());
    }
}
fn add_step(cx: &mut Cx, file: &str, all: &[quest::Part]) {
    let free = |n: &String| !all.iter().any(|p| p.0 == *n);
    let id = (all.len()..).map(|n| format!("step{n}")).find(free).unwrap();
    let new = json!({ "id": id, "text": "What the player has to do" });
    if cx.ed.edit("New step", |p| p.add_table(file, "step", true, new)).is_some() {
        cx.ed.story.quest.pick = Some(id);
    }
}

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let (mut fit, mut more) = (false, false);
    bar(ui, cx, |ui, cx| {
        let now = cx.ed.story.quest.name.clone();
        if let Some(n) = choose(ui, cx, "quests", "toml", &now, "Choose a quest") {
            cx.ed.story.quest.open(&n);
        }
        if widgets::mini(ui, icons::FLAG, "New quest").clicked() {
            cx.ed.run("story.quest");
        }
        if cx.ed.story.quest.name.is_empty() {
            return;
        }
        ui.separator();
        more = widgets::mini(ui, icons::PLUS, "New step at the end").clicked();
        fit = widgets::mini(ui, icons::CORNERS_OUT, "Show everything").clicked();
        if widgets::mini(ui, icons::PLAY, "Begin this quest in the game").clicked() {
            live::run(cx, format!("require('skald/quests').begin('{}')", cx.ed.story.quest.name));
        }
        let state = cx.ed.story.now.quests[&cx.ed.story.quest.name]["state"].as_str();
        if let Some(s) = state {
            ui.label(RichText::new(format!("{}  {s} in the game", icons::FLAG)).size(12.0).color(theme::GOOD));
        }
    });
    let name = cx.ed.story.quest.name.clone();
    let file = format!("quests/{name}.toml");
    if name.is_empty() || cx.ed.docs.p.open(&file).is_err() {
        cx.ed.story.quest.name.clear();
        return widgets::empty(ui, icons::FLAG, "No quest is open", "Choose one above, or start a new one");
    }
    let all = quest::parts(&cx.ed.docs.p, &file);
    if more {
        return add_step(cx, &file, &all);
    }
    let r = cx.ed.docs.p.revision();
    let g = cx.ed.story.quest.graph(r, || quest::graph(&all));
    let pick = cx.ed.story.quest.pick.as_deref().and_then(|k| g.find(k));
    let (left, right) = halves(ui, pick.is_some_and(|i| i < all.len()));
    let s = &mut cx.ed.story;
    if fit {
        s.quest.view = graph::View::whole();
    }
    let mut view = s.quest.view;
    let mood = |i: usize| quest::mood(&s.now.quests, &name, &g.nodes[i].key);
    let did = ui.scope_builder(UiBuilder::new().max_rect(left), |ui| graph::show(ui, &g, &mut view, pick, mood)).inner;
    s.quest.view = view;
    if let Some((i, _)) = did.click {
        s.quest.pick = Some(g.nodes[i].key.clone());
    } else if did.away {
        s.quest.pick = None;
    }
    let Some(i) = pick.filter(|i| *i < all.len()) else { return };
    let (id, thing, _) = &all[i];
    ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
        ui.horizontal(|ui| {
            ui.label(theme::strong(if i == 0 { "The quest" } else { id }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if i > 0 && all.len() > 2 && widgets::mini(ui, icons::TRASH, "Delete this step").clicked() {
                    cx.ed.edit(&format!("Delete step {id}"), |p| p.delete(&[(*thing).into()]));
                    cx.ed.story.quest.pick = None;
                }
            });
        });
        ScrollArea::vertical().auto_shrink(false).id_salt(("fields", i)).show(ui, |ui| {
            form::show(ui, cx, &[(*thing).into()], &quest::fields(i > 0), "");
        });
    });
    // Wer einen Schritt umbenennt, behält ihn in der Hand
    let now = cx.ed.docs.p.get(*thing, "id").and_then(|v| v.as_str().map(String::from));
    if let Some(n) = now.filter(|n| i > 0 && n != id && cx.ed.story.quest.pick.as_ref() == Some(id)) {
        cx.ed.story.quest.pick = Some(n);
    }
}

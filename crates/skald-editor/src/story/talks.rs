//! Seite „Conversations“: der Graph eines Gesprächs und daneben der Text des gewählten Knotens.
use super::{bar, choose, file_name, halves, ink, live, talk};
use crate::{
    editor::Cx,
    graph::{self, Mood},
    prompt::Prompt,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Align, Key, Layout, RichText, ScrollArea, TextEdit, Ui, UiBuilder};

fn file(cx: &Cx) -> String {
    format!("dialogue/{}.talk", cx.ed.story.talk.name)
}
pub fn create(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("dialogue/{name}.talk");
    let text = "// What is said here. Format: skald docs dialogue\n== start\n: Someone is about to speak.\n-> end\n";
    let done = cx.ed.edit("New conversation", |p| {
        p.create(&file)?;
        p.set_text(&file, text)
    });
    if done.is_some() {
        cx.ed.open_story(&file);
        cx.ed.story.talk.pick = Some("start".into());
    }
}
fn new_node(cx: &mut Cx, name: &str) {
    let name = name.trim().replace([' ', '-'], "_");
    let f = file(cx);
    let Some(mut t) = cx.ed.docs.p.text(&f).filter(|_| !name.is_empty()) else { return };
    if cx.ed.docs.p.table(&f, &name).is_some() {
        return cx.ed.toasts.add(Tone::Bad, format!("There is already a node '{name}'"));
    }
    if !t.ends_with("\n\n") {
        t.push('\n');
    }
    t += &format!("== {name}\n: …\n-> end\n");
    cx.ed.edit(&format!("New node {name}"), |p| p.set_text(&f, &t));
    cx.ed.story.talk.pick = Some(name);
}
fn rename(cx: &mut Cx, new: &str) {
    let new = new.trim().replace([' ', '-'], "_");
    let f = file(cx);
    let (Some(old), Some(t)) = (cx.ed.story.talk.pick.clone(), cx.ed.docs.p.text(&f)) else { return };
    if new.is_empty() || new == old {
        return;
    }
    if cx.ed.docs.p.table(&f, &new).is_some() {
        return cx.ed.toasts.add(Tone::Bad, format!("There is already a node '{new}'"));
    }
    cx.ed.edit(&format!("Rename {old} to {new}"), |p| p.set_text(&f, &talk::rename(&t, &old, &new)));
    cx.ed.story.talk.pick = Some(new);
}

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let mut fit = false;
    bar(ui, cx, |ui, cx| {
        let now = cx.ed.story.talk.name.clone();
        if let Some(n) = choose(ui, cx, "dialogue", "talk", &now, "Choose a conversation") {
            cx.ed.story.talk.open(&n);
        }
        if widgets::mini(ui, icons::CHAT_TEXT, "New conversation").clicked() {
            cx.ed.run("story.talk");
        }
        if cx.ed.story.talk.name.is_empty() {
            return;
        }
        ui.separator();
        if widgets::mini(ui, icons::PLUS, "New node").clicked() {
            let hint = "Letters, digits and _. Other nodes reach it with -> name";
            cx.ed.prompt = Some(Prompt::new("New node", hint, "", new_node));
        }
        fit = widgets::mini(ui, icons::CORNERS_OUT, "Show everything").clicked();
        if widgets::mini(ui, icons::FILE_TEXT, "Open the file").clicked() {
            cx.ed.open_file(&file(cx));
        }
        let now = &cx.ed.story.now;
        if !now.talk.is_empty() {
            let t = format!("{}  Running: {}/{}", icons::CHAT_CIRCLE_DOTS, now.talk, now.node);
            let l = ui.link(RichText::new(t).size(12.0).color(theme::GOOD));
            if l.on_hover_text("Show it").clicked() {
                let (t, n) = (now.talk.clone(), now.node.clone());
                cx.ed.story.talk.open(&t);
                cx.ed.story.talk.pick = Some(n);
                fit = true;
            }
        }
    });
    let f = file(cx);
    if cx.ed.story.talk.name.is_empty() || cx.ed.docs.p.open(&f).is_err() {
        cx.ed.story.talk.name.clear();
        return widgets::empty(ui, icons::CHATS, "No conversation is open", "Choose one above, or start a new one");
    }
    let nodes = talk::nodes(&cx.ed.docs.p, &f);
    let r = cx.ed.docs.p.revision();
    let g = cx.ed.story.talk.graph(r, || talk::graph(&nodes));
    let pick = cx.ed.story.talk.pick.as_deref().and_then(|k| g.find(k));
    let own = pick.is_some_and(|i| i < nodes.len());
    let (left, right) = halves(ui, own);
    let s = &mut cx.ed.story;
    if fit {
        s.talk.view = graph::View::whole();
    }
    let (now, name) = (&s.now, &s.talk.name);
    let mood = |i: usize| {
        let key = &g.nodes[i].key;
        match i {
            _ if now.talk == *name && now.node == *key => Mood::Live,
            _ if i >= nodes.len() => {
                if key.contains('/') {
                    Mood::Ghost
                } else {
                    Mood::Bad
                }
            }
            _ if now.seen.contains(&format!("{name}/{key}")) => Mood::Seen,
            _ => Mood::Plain,
        }
    };
    let mut view = s.talk.view;
    let did = ui.scope_builder(UiBuilder::new().max_rect(left), |ui| graph::show(ui, &g, &mut view, pick, mood)).inner;
    s.talk.view = view;
    if let Some((i, _)) = did.click {
        s.talk.pick = Some(g.nodes[i].key.clone());
        ui.ctx().memory_mut(|m| m.focused().into_iter().for_each(|f| m.surrender_focus(f)));
    } else if did.away {
        s.talk.pick = None;
    }
    // Ein Kasten aus einer anderen Datei führt dorthin
    if let Some((to, node)) = did.double.and_then(|i| g.nodes[i].key.split_once('/')) {
        s.talk.open(to);
        s.talk.pick = Some(node.into());
    }
    if let Some(i) = pick.filter(|_| own) {
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| node(ui, cx, &f, &nodes, i));
    }
}
/// Text eines Knotens. Er gilt, sobald man das Feld verlässt oder Strg+Eingabe drückt
fn node(ui: &mut Ui, cx: &mut Cx, file: &str, all: &[(String, String)], i: usize) {
    let (key, now) = &all[i];
    let name = cx.ed.story.talk.name.clone();
    ui.horizontal(|ui| {
        ui.label(theme::strong(key));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::mini(ui, icons::TRASH, "Delete this node").clicked() {
                let rest: String = all.iter().filter(|n| n.0 != *key).map(|n| n.1.as_str()).collect();
                let head = cx.ed.docs.p.root(file).and_then(|r| cx.ed.docs.p.source(r)).unwrap_or_default();
                cx.ed.edit(&format!("Delete node {key}"), |p| p.set_text(file, &(head + &rest)));
            }
            if widgets::mini(ui, icons::TEXTBOX, "Rename it, everywhere in this file").clicked() {
                let hint = "Every jump to it in this file changes too";
                cx.ed.prompt = Some(Prompt::new("Rename the node", hint, key, rename));
            }
            if widgets::mini(ui, icons::PLAY, "Play the conversation from here").clicked() {
                live::play(cx, &name, key);
            }
        });
    });
    let id = ui.scope_id().with(("node", file, key));
    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| now.clone());
    let done = ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Enter));
    let open = t != *now;
    // Mit dem, was gerade im Feld steht, prüft es die Engine selbst
    let cast = cx.live.as_ref().map(|l| l.game.world.borrow().story.speakers()).unwrap_or_default();
    let mut whole = cx.ed.docs.p.root(file).and_then(|r| cx.ed.docs.p.source(r)).unwrap_or_default();
    let above = whole.lines().count() + all[..i].iter().map(|n| n.1.lines().count()).sum::<usize>();
    for (k, n) in all.iter().enumerate() {
        whole += if k == i { &t } else { &n.1 };
        if !whole.ends_with('\n') {
            whole.push('\n');
        }
    }
    let bad = talk::check(&name, &whole, &cast);
    let foot = if bad.is_some() { 46.0 } else { 20.0 };
    let high = ui.available_height() - foot;
    let r = ScrollArea::vertical().max_height(high).auto_shrink(false).id_salt("text").show(ui, |ui| {
        let mut paint = |ui: &Ui, t: &dyn egui::TextBuffer, w: f32| ink::layout(ui, t, w);
        let edit = TextEdit::multiline(&mut t).code_editor().desired_width(f32::INFINITY).layouter(&mut paint);
        ui.push_id((file, key), |ui| ui.add(edit.desired_rows((high / 17.0) as usize))).inner
    });
    match bad {
        Some(e) => {
            // Die Meldung zählt Zeilen der Datei, hier zählen die des Knotens
            let e = match e.strip_prefix("line ").and_then(|r| r.split_once(':')) {
                Some((n, rest)) => match n.parse::<usize>().ok().and_then(|n| n.checked_sub(above)) {
                    Some(n @ 1..) if n <= t.lines().count() => format!("line {n} here:{rest}"),
                    _ => e,
                },
                None => e,
            };
            ui.label(RichText::new(format!("{}  {e}", icons::WARNING)).size(11.5).color(theme::BAD));
        }
        None => {
            let t = if open { "Ctrl+Enter or a click elsewhere takes it over" } else { "The game accepts this text" };
            ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
        }
    }
    let r = r.inner;
    if r.has_focus() && !done {
        ui.data_mut(|d| d.insert_temp(id, t));
        return;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    if (r.lost_focus() || done) && t != *now {
        if !t.ends_with('\n') {
            t.push('\n');
        }
        let thing = cx.ed.docs.p.table(file, key);
        cx.ed.edit(&format!("Edit {name}/{key}"), |p| p.set_source(thing.unwrap(), &t));
        // Vielleicht heißt er jetzt anders
        let own = t.lines().find_map(|l| l.strip_prefix("==")).map(|n| n.trim_matches(['=', ' ']).to_string());
        cx.ed.story.talk.pick = own.or(Some(key.clone()));
    }
}

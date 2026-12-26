use super::{
    fields,
    forms::{self, Line},
    order,
    sheet::Sheet,
};
use crate::{
    drag::Load,
    editor::Cx,
    edits::objects::run,
    fuzzy,
    inspector::{cell::many, form::Change, names},
    named::Named,
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use anyhow::{Context, Result};
use egui::{Button, DragAndDrop, Key, Popup, PopupCloseBehavior, RichText, Role, ScrollArea, Ui, vec2};
use skald_core::scene::object::{Component, Owner};
use skald_edit::{Item, Project, Value, json};

const FOLDER: &str = "scripts/components/";

pub struct Draft {
    word: String,
    title: String,
    have: serde_json::Map<String, Value>,
    lines: Vec<Line>,
}
struct Hit {
    word: String,
    title: String,
    help: String,
    from: String,
}

fn list(p: &Project, sheet: &Sheet, search: &str) -> Vec<Hit> {
    let has = |word: &String| sheet.parts.iter().any(|part| part.word == *word);
    let mut hits: Vec<(i32, usize, Hit)> = vec![];
    for c in p.components.iter() {
        let word = p.components.word(c);
        if has(&word) {
            continue;
        }
        let title = names::plain(&c.name);
        let score = fuzzy::score(search, &title).or_else(|| fuzzy::score(search, &c.name));
        let far = || c.help.to_lowercase().contains(&search.to_lowercase()).then_some(-1000);
        if let Some(score) = score.or_else(far) {
            let from = if c.from == Owner::Engine { String::new() } else { c.from.to_string() };
            hits.push((-score, order::rank(&c.name), Hit { word, title, help: c.help.clone(), from }));
        }
    }
    let score = |s: i32| if search.is_empty() { 0 } else { s };
    hits.sort_by(|a, b| (score(a.0), a.1, &a.2.title).cmp(&(score(b.0), b.1, &b.2.title)));
    hits.into_iter().map(|h| h.2).collect()
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, draft: &mut Option<Draft>) {
    if let Some(open) = draft.take() {
        *draft = ask(ui, cx, sheet, open);
    }
    ui.add_space(6.0);
    let text = RichText::new(format!("{}  Component", icons::PLUS)).color(theme::BRIGHT);
    let button = ui.add_sized(vec2(ui.available_width(), 26.0), Button::new(text));
    button.named(Role::Button, "Add component");
    if let Some(name) = dropped(ui, &button) {
        *draft = begin(cx, sheet, &name);
    }
    let button = button.on_hover_text("Give the object one more ability, or drop a script of a component here");
    let id = button.id.with("search");
    if button.clicked() {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    let mut chosen = None;
    let mut fresh = false;
    let popup = Popup::menu(&button).width(300.0).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    popup.show(|ui| {
        let old: Option<String> = ui.data(|d| d.get_temp(id));
        let mut search = old.clone().unwrap_or_default();
        let field = widgets::field(ui, &mut search, "Search the components");
        if old.is_none() {
            field.request_focus();
        }
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let hits = list(&cx.ed.docs.p, sheet, &search);
        ui.data_mut(|d| d.insert_temp(id, search));
        chosen = hits.first().filter(|_| enter).map(|h| h.word.clone());
        ScrollArea::vertical().max_height(340.0).auto_shrink([false, true]).show(ui, |ui| {
            for hit in &hits {
                let mut text = format!("{}   {}", order::icon(&hit.word), hit.title);
                if !hit.from.is_empty() {
                    text += &format!("   {}", hit.from);
                }
                let r = ui.selectable_label(false, text);
                r.named(Role::Button, &hit.title);
                let r = if hit.help.is_empty() { r } else { r.on_hover_text(&hit.help) };
                if r.clicked() {
                    chosen = Some(hit.word.clone());
                }
            }
        });
        ui.separator();
        let new = ui.button(format!("{}   New script …", icons::CODE));
        new.named(Role::Button, "New script");
        fresh = new.clicked();
        if chosen.is_some() || fresh {
            ui.close();
        }
    });
    if let Some(word) = chosen {
        *draft = begin(cx, sheet, &word);
    }
    if fresh {
        let hint = "Name of the component: a-z, 0-9 and _. It gets a file in scripts/components/";
        cx.ed.prompt = Some(Prompt::new("New script", hint, "", new_script));
    }
}
fn new_script(cx: &mut Cx, text: &str) {
    let name = text.trim().to_string();
    let items: Vec<Item> = cx.ed.select.items().to_vec();
    let made = cx.ed.edit("", |p| {
        let answer = p.act("component.new", &skald_edit::actions::Args::from(json!({ "name": name })))?;
        let file = answer.more.get("file").and_then(Value::as_str).map(String::from);
        run(p, "component.add", &items, json!({ "name": name }))?;
        file.context("the new script has no file")
    });
    if let Some(file) = made {
        cx.ed.open_script(&file, None);
    }
}
fn dropped(ui: &Ui, button: &egui::Response) -> Option<String> {
    let load = DragAndDrop::payload::<Load>(ui.ctx())?;
    let name = match &*load {
        Load::Files(files) => files.iter().find_map(|f| f.strip_prefix(FOLDER)?.strip_suffix(".luau"))?.to_string(),
        Load::Component { name, .. } => name.clone(),
        _ => return None,
    };
    let hot = ui.rect_contains_pointer(button.rect);
    let line = egui::Stroke::new(if hot { 2.0 } else { 1.0 }, theme::ACCENT);
    ui.painter().rect_stroke(button.rect, 4.0, line, egui::StrokeKind::Inside);
    if !hot || !ui.input(|i| i.pointer.any_released()) {
        return None;
    }
    DragAndDrop::clear_payload(ui.ctx());
    Some(name)
}
pub fn begin(cx: &mut Cx, sheet: &Sheet, word: &str) -> Option<Draft> {
    let component = match cx.ed.docs.p.components.find(word) {
        Ok(component) => component.clone(),
        Err(why) => {
            cx.ed.toasts.add(crate::toast::Tone::Bad, why);
            return None;
        }
    };
    let must = |c: &Component| c.fields.iter().filter(|f| f.must).cloned().collect::<Vec<_>>();
    let have = must(&component).iter().filter_map(|f| Some((f.name.clone(), forms::start(f)?))).collect();
    let lines = forms::lines(word, &must(&component));
    finish(cx, sheet, Draft { word: word.into(), title: names::plain(&component.name), have, lines })
}
fn finish(cx: &mut Cx, sheet: &Sheet, draft: Draft) -> Option<Draft> {
    let key = |l: &Line| l.path.rsplit('.').next().unwrap_or_default().to_string();
    if draft.lines.iter().any(|l| l.must && !draft.have.contains_key(&key(l))) {
        return Some(draft);
    }
    let done = add(&mut cx.ed.docs.p, &sheet.items, &draft);
    cx.ed.told(done);
    None
}
fn add(p: &mut Project, items: &[Item], draft: &Draft) -> Result<skald_edit::actions::Answer> {
    run(p, "component.add", items, json!({ "name": draft.word, "with": draft.have }))
}
fn ask(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, mut draft: Draft) -> Option<Draft> {
    let mut gone = false;
    let title = format!("{} needs", draft.title);
    widgets::section_as(ui, "a new component", &title, order::icon(&draft.word), true, |ui| {
        gone = widgets::mini(ui, icons::X, "Do not add it").clicked();
    });
    let mut new = None;
    for line in &draft.lines {
        let key = line.path.rsplit('.').next().unwrap_or_default();
        let now = draft.have.get(key).cloned().unwrap_or_default();
        let row = super::row::Row {
            path: &line.path,
            title: &line.field.title,
            help: line.field.help,
            own: true,
            many: many(line.field.hint, &now),
            ..Default::default()
        };
        let mut change = None;
        super::row::show(ui, cx, &row, |_, _| {}, |ui, cx| change = fields::input(ui, cx, sheet, line, &[now]));
        let value = match change {
            Some(Change::All(v)) => Some(v),
            Some(Change::Each(all)) => all.into_iter().next(),
            None => None,
        };
        new = new.or(value.filter(|v| !v.is_null() && *v != "").map(|v| (key.to_string(), v)));
    }
    if gone {
        return None;
    }
    let Some((key, value)) = new else { return Some(draft) };
    draft.have.insert(key, value);
    finish(cx, sheet, draft)
}

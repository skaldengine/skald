//! Animationen aus `anims/`: Haltungen auf einer Zeitachse, Marker für Skripte, daneben die Figur in voller Grafik.
mod beast;
mod fields;
mod lane;
mod read;

use crate::{
    action::Action,
    asset::{Asset, AssetKind},
    editor::Cx,
    fuzzy,
    graph::sheet::{choose, file_name},
    inspector::{form, value::tidy},
    panel::{Home, Panel, PanelInfo},
    preview,
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, Rect, RichText, ScrollArea, Stroke, Ui, UiBuilder, vec2};
use read::Clip;
use serde_json::{Value, json};

pub const PANEL: PanelInfo = PanelInfo {
    id: "clips",
    title: "Animation",
    icon: icons::PERSON_ARMS_SPREAD,
    help: "Clips of a character: poses on a time line, markers for scripts, and the character that shows them",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[
    Action::new("clips.new", "New animation …", "", |cx| {
        let hint = "Name of the clip in this file. Scripts play it with e:play(\"name\")";
        cx.ed.prompt = Some(Prompt::new("New animation", hint, "", create));
    })
    .icon(icons::PLUS)
    .when(|cx| !cx.ed.clips.file.is_empty()),
    Action::new("clips.file", "New animation file …", "", |cx| {
        let hint = "File in anims/. A character names it under anims";
        cx.ed.prompt = Some(Prompt::new("New animation file", hint, "", create_file));
    })
    .icon(icons::PERSON_ARMS_SPREAD)
    .menu("Create"),
];

/// Haltung oder Marker
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pick {
    pub list: &'static str,
    pub nr: usize,
}
#[derive(Default)]
pub struct Clips {
    /// Datei ohne Ordner und Endung
    pub file: String,
    pub name: String,
    pub pick: Option<Pick>,
    pub time: f32,
    pub playing: bool,
    /// Wer es vormacht. Leer: die erste Figur mit dieser Datei
    pub who: String,
    find: String,
    /// Stand des Textes und Figuren, die diese Datei benutzen
    cast: Option<(u64, String, Vec<String>)>,
    beast: bool,
}
/// Drei Stellen hinter dem Komma
fn round(t: f32) -> Value {
    tidy((t as f64 * 1e3).round() / 1e3)
}
impl crate::Editor {
    /// `anims/held.toml` hier zeigen. `false`: gehört nicht hierher
    pub fn open_clips(&mut self, file: &str) -> bool {
        let Some(n) = file.strip_prefix("anims/").and_then(|f| f.strip_suffix(".toml")) else { return false };
        self.clips = Clips { file: n.into(), ..Default::default() };
        self.show.push("clips".into());
        true
    }
}
fn create_file(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("anims/{name}.toml");
    let done = cx.ed.edit("New animation file", |p| {
        p.create(&file)?;
        p.add_table(&file, "stand", false, json!({ "key": [{ "t": 0 }] }))
    });
    if done.is_some() {
        cx.ed.open_clips(&file);
        cx.ed.clips.name = "stand".into();
    }
}
fn create(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let file = format!("anims/{}.toml", cx.ed.clips.file);
    // Eine Bewegung beginnt und endet in derselben Haltung
    let v = json!({ "key": [{ "t": 0 }, { "t": 0.6 }] });
    if cx.ed.edit(&format!("New animation {name}"), |p| p.add_table(&file, &name, false, v)).is_some() {
        let k = &mut cx.ed.clips;
        (k.name, k.pick, k.time) = (name, Some(Pick { list: "key", nr: 0 }), 0.0);
    }
}
/// Figuren, deren `anims` diese Datei ist
fn cast(cx: &Cx, file: &str) -> Vec<String> {
    let Some(l) = &cx.live else { return vec![] };
    let of = |n: &String| {
        let t: toml::Table = l.a.toml(&format!("characters/{n}.toml")).ok()?;
        (t.get("anims")?.as_str()? == file).then(|| n.clone())
    };
    l.a.characters().unwrap_or_default().iter().filter_map(of).collect()
}

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head(ui, cx);
        let file = format!("anims/{}.toml", cx.ed.clips.file);
        if cx.ed.clips.file.is_empty() || cx.ed.docs.p.open(&file).is_err() {
            cx.ed.clips.file.clear();
            let more = "Choose a file above. A character says in characters/ which one it uses";
            return widgets::empty(ui, icons::PERSON_ARMS_SPREAD, "No animations are open", more);
        }
        let all = read::read(&cx.ed.docs.p, &file, cx.ed.clips.beast);
        if !all.iter().any(|c| c.name == cx.ed.clips.name) {
            cx.ed.clips.name = all.first().map(|c| c.name.clone()).unwrap_or_default();
            cx.ed.clips.pick = None;
        }
        let area = ui.available_rect_before_wrap();
        let (left, rest) = area.split_left_right_at_x(area.left() + 158.0);
        let (mid, right) = rest.split_left_right_at_x(rest.right() - (rest.width() * 0.34).clamp(230.0, 420.0));
        let line = Stroke::new(1.0, theme::LINE);
        ui.painter().vline(left.right(), area.y_range(), line);
        ui.painter().vline(right.left(), area.y_range(), line);
        let part = |ui: &mut Ui, r: Rect, f: &mut dyn FnMut(&mut Ui)| {
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| f(ui));
        };
        part(ui, left, &mut |ui| list(ui, cx, &all));
        let name = cx.ed.clips.name.clone();
        let Some(c) = all.iter().find(|c| c.name == name) else {
            return widgets::empty(ui, icons::PERSON_ARMS_SPREAD, "This file is empty", "The plus above adds a clip");
        };
        let whole = c.motion().and_then(|m| Some(cx.live.as_ref()?.a.libs.clip(m).ok()?.take.len()));
        let secs = c.secs(whole);
        run(ui, cx, c, secs);
        let low = (lane::height(c) + 4.0).min(mid.height() * 0.6);
        let (top, bottom) = mid.split_top_bottom_at_y(mid.bottom() - low);
        part(ui, top, &mut |ui| stage(ui, cx, c, secs));
        part(ui, bottom, &mut |ui| lane::ui(ui, cx, c, secs));
        part(ui, right.shrink2(vec2(8.0, 6.0)), &mut |ui| details(ui, cx, c));
    }
}
fn head(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        let now = cx.ed.clips.file.clone();
        if let Some(n) = choose(ui, cx, "anims", "toml", &now, "Choose animations") {
            cx.ed.clips = Clips { file: n, ..Default::default() };
        }
        if now.is_empty() {
            return;
        }
        if widgets::mini(ui, icons::PLUS, "New animation").clicked() {
            cx.ed.run("clips.new");
        }
        ui.separator();
        let (i, tip) = if cx.ed.clips.playing { (icons::PAUSE, "Stop") } else { (icons::PLAY, "Play here") };
        if widgets::mini(ui, i, tip).clicked() {
            cx.ed.clips.playing = !cx.ed.clips.playing;
        }
        ui.separator();
        let r = cx.ed.docs.p.revision();
        if cx.ed.clips.cast.as_ref().is_none_or(|c| (c.0, &c.1) != (r, &now)) && cx.live.is_some() {
            let who = cast(cx, &now);
            let l = cx.live.as_ref();
            let t = who.first().and_then(|n| l?.a.toml::<toml::Table>(&format!("characters/{n}.toml")).ok());
            cx.ed.clips.beast = t.is_some_and(|t| t.contains_key("beast"));
            cx.ed.clips.cast = Some((r, now.clone(), who));
        }
        let who = cx.ed.clips.cast.as_ref().map(|c| c.2.clone()).unwrap_or_default();
        if !who.contains(&cx.ed.clips.who) {
            cx.ed.clips.who = who.first().cloned().unwrap_or_default();
        }
        if who.is_empty() {
            ui.label(RichText::new("No character uses this file yet").size(11.5).color(theme::FAINT));
            return;
        }
        ui.label(RichText::new("shown by").size(11.5).color(theme::FAINT));
        let k = &mut cx.ed.clips.who;
        ComboBox::from_id_salt("who").width(130.0).selected_text(k.as_str()).icon(widgets::caret).show_ui(ui, |ui| {
            for w in &who {
                ui.selectable_value(k, w.clone(), w);
            }
        });
    });
    ui.add_space(2.0);
}
fn list(ui: &mut Ui, cx: &mut Cx, all: &[Clip]) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(5.0);
        ui.set_width(148.0);
        widgets::search(ui, &mut cx.ed.clips.find, "Search");
    });
    let q = cx.ed.clips.find.clone();
    ScrollArea::vertical().auto_shrink(false).id_salt("list").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for c in all.iter().filter(|c| fuzzy::score(&q, &c.name).is_some()) {
            let icon = if c.motion().is_some() { icons::FILM_STRIP } else { icons::PERSON_ARMS_SPREAD };
            let on = c.name == cx.ed.clips.name;
            let t = RichText::new(format!("{icon}  {}", c.name)).size(12.0);
            if ui.selectable_label(on, t).clicked() {
                let k = &mut cx.ed.clips;
                (k.name, k.pick, k.time) = (c.name.clone(), None, 0.0);
            }
        }
    });
}
/// Zeit vergeht nur hier, das Spiel weiß davon nichts
fn run(ui: &Ui, cx: &mut Cx, c: &Clip, secs: f32) {
    let k = &mut cx.ed.clips;
    if k.playing {
        k.time += ui.input(|i| i.stable_dt).min(0.1);
        // Am Ende kurz stehen bleiben, damit man die letzte Haltung sieht
        let end = if c.v["loop"] == true { secs } else { secs + 0.5 };
        if k.time > end {
            k.time = 0.0;
        }
        ui.ctx().request_repaint();
    } else {
        k.time = k.time.clamp(0.0, secs.max(0.0));
    }
}
fn stage(ui: &mut Ui, cx: &mut Cx, c: &Clip, secs: f32) {
    let r = ui.available_rect_before_wrap().shrink(6.0);
    let who = cx.ed.clips.who.clone();
    if who.is_empty() {
        let t = "Set anims in characters/<name>.toml to this file, then that character shows it here";
        return widgets::empty(ui, icons::PERSON, "Nobody to show it", t);
    }
    let asset = Asset { kind: AssetKind::Character, name: who };
    let t = cx.ed.clips.time.min(secs);
    preview::posed(ui, cx, &asset, Some(preview::Pose { clip: c.name.clone(), t }), r);
    let text = format!("{:.2} / {secs:.2} s", cx.ed.clips.time.min(secs));
    let font = egui::FontId::proportional(11.5);
    ui.painter().text(r.left_bottom() + vec2(4.0, -4.0), egui::Align2::LEFT_BOTTOM, text, font, theme::WEAK);
}
fn details(ui: &mut Ui, cx: &mut Cx, c: &Clip) {
    let items = [c.thing.into()];
    let all = |p: Pick| if p.list == "key" { c.keys().len() } else { c.events().len() };
    let pick = cx.ed.clips.pick.filter(|p| p.nr < all(*p));
    ui.horizontal(|ui| {
        let title = match pick {
            Some(p) if p.list == "key" => format!("Pose {} of {}", p.nr + 1, all(p)),
            Some(p) => format!("Marker {} of {}", p.nr + 1, all(p)),
            None => c.name.clone(),
        };
        ui.label(theme::strong(title));
        let Some(p) = pick else { return };
        if widgets::mini(ui, icons::ARROW_LEFT, "Back to the clip").clicked() {
            cx.ed.clips.pick = None;
        }
        // Ohne eine einzige Haltung wäre es keine Animation
        let last = p.list == "key" && all(p) < 2;
        if !last && widgets::mini(ui, icons::TRASH, "Delete").clicked() {
            cx.ed.edit("Delete a key", |q| q.unset(c.thing, &format!("{}.{}", p.list, p.nr)));
            cx.ed.clips.pick = None;
        }
    });
    ui.add_space(3.0);
    ScrollArea::vertical().auto_shrink(false).id_salt((&c.name, pick.map(|p| (p.list, p.nr)))).show(ui, |ui| {
        let fields = match pick {
            Some(p) if p.list == "key" => fields::pose(c, p.nr),
            Some(p) => fields::event(p.nr),
            None => fields::clip(c),
        };
        // Ohne Überschrift sind es wenige, sie stehen einfach untereinander
        if fields.iter().all(|f| f.section.is_empty()) {
            fields.iter().for_each(|f| form::row(ui, cx, &items, f));
        } else {
            form::show(ui, cx, &items, &fields, "");
        }
        if pick.is_none() {
            ui.add_space(8.0);
            let t = "Click a diamond to change a pose. Double click a line to add one at that moment";
            ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
        }
    });
}

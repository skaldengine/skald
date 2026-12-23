//! Effekte: Vorschau, die läuft, darunter ihre Teile und die Felder des gewählten. Alles steht in `effects/<name>.toml`.
//! Was die Engine mitbringt, lässt sich ansehen und mit einem Knopf für dieses Spiel übernehmen.
mod fields;
mod parts;
mod presets;

use crate::{
    action::Action,
    asset::{Asset, AssetKind},
    editor::Cx,
    graph::sheet::file_name,
    inspector::{form, pick},
    library::uses,
    panel::{Home, Panel, PanelInfo},
    preview::{self, Run},
    prompt::Prompt,
    theme::{self, icons, widgets},
    toast::Tone,
    viewport,
};
use egui::{Rect, RichText, ScrollArea, Ui, UiBuilder, vec2};
use skald_core::{effects::built_in_texts, scene::EffectAt};
use skald_edit::{Item, ThingId, json};

pub const PANEL: PanelInfo = PanelInfo {
    id: "effects",
    title: "Effects",
    icon: icons::SPARKLE,
    help: "Sparks, smoke, dust and drops, with a preview that runs while you change them",
    home: Home::Right,
    actions: ACTIONS,
    make: || Box::new(Sheet::default()),
};
const ACTIONS: &[Action] = &[
    Action::new("effect.new", "New effect …", "", |cx| {
        let hint = "Its name in effects/. Things use it through their field Effect, scripts with fx:play";
        cx.ed.prompt = Some(Prompt::new("New effect", hint, "", |cx, n| create(cx, n, None)));
    })
    .icon(icons::SPARKLE)
    .menu("Create"),
    Action::new("effect.copy", "Duplicate the effect …", "", |cx| {
        let name = format!("{}_2", cx.ed.effects.name);
        let run = |cx: &mut Cx, n: &str| {
            let from = source(cx, &cx.ed.effects.name.clone());
            create(cx, n, from);
        };
        cx.ed.prompt = Some(Prompt::new("Duplicate the effect", "A copy under a new name", &name, run));
    })
    .icon(icons::COPY)
    .when(|cx| !cx.ed.effects.name.is_empty()),
    Action::new("effect.try", "Set the effect off where the camera looks", "", set_off)
        .icon(icons::PLAY)
        .when(|cx| !cx.ed.effects.name.is_empty() && cx.live.is_some()),
];

#[derive(Default)]
pub struct Open {
    /// Leer: keiner
    pub name: String,
    /// Er liegt im Spiel und lässt sich ändern
    own: bool,
    /// Seine Datei gibt es, sie lässt sich aber nicht lesen
    wrong: Option<String>,
    /// Stand des Textes, zu dem das gilt
    seen: Option<u64>,
}
impl Open {
    /// Kann gerade jemand an ihm ziehen?
    pub fn held(&self) -> bool {
        self.own
    }
}
impl crate::Editor {
    /// Diesen Effekt zeigen
    pub fn open_effect(&mut self, name: &str) {
        self.effects = Open { name: name.into(), ..Default::default() };
        self.show.push("effects".into());
    }
}
fn file(name: &str) -> String {
    format!("effects/{name}.toml")
}
/// Sein Text, ob er im Spiel, in einem Paket oder in der Engine steht
fn source(cx: &Cx, name: &str) -> Option<String> {
    let f = file(name);
    let own = cx.ed.docs.p.text(&f).filter(|t| !t.trim().is_empty());
    own.or_else(|| cx.live.as_ref()?.a.text(&f).ok())
        .or_else(|| built_in_texts().iter().find(|t| t.0 == name).map(|t| t.1.to_string()))
}
fn check(cx: &mut Cx) {
    let (r, name) = (cx.ed.docs.p.revision(), cx.ed.effects.name.clone());
    if name.is_empty() || cx.ed.effects.seen == Some(r) {
        return;
    }
    let (f, p) = (file(&name), &mut cx.ed.docs.p);
    let there = p.game().join(&f).is_file();
    let open = p.open(&f);
    let own = open.is_ok() && p.text(&f).is_some_and(|t| !t.trim().is_empty());
    let wrong = open.err().filter(|_| there).map(|e| format!("{e:#}"));
    cx.ed.effects = Open { name, own, wrong, seen: Some(r) };
}
/// Leerer oder kopierter Effekt unter einem neuen Namen
fn create(cx: &mut Cx, name: &str, from: Option<String>) {
    let Some(name) = file_name(name) else { return };
    if source(cx, &name).is_some() {
        cx.ed.toasts.add(Tone::Bad, format!("There already is an effect called {name}"));
        return cx.ed.open_effect(&name);
    }
    let text =
        from.unwrap_or_else(|| format!("# What it is for\nrange = 60\n\n[[emitter]]\n{}", presets::PRESETS[0].2));
    if write(cx, &name, &text, &format!("New effect {name}")) {
        cx.ed.open_effect(&name);
    }
}
fn write(cx: &mut Cx, name: &str, text: &str, label: &str) -> bool {
    let f = file(name);
    let done = cx.ed.edit(label, |p| {
        p.open_or_create(&f)?;
        p.set_text(&f, text)
    });
    done.is_some()
}
/// Den ausgewählten Dingen diesen Effekt geben
pub fn give(cx: &mut Cx, name: &str) {
    let can = |i: &Item| cx.ed.docs.p.info(i.thing).is_some_and(|i| ["entity", "place"].contains(&i.key.as_str()));
    let items: Vec<ThingId> = cx.ed.select.items().iter().filter(|i| can(i)).map(|i| i.thing).collect();
    if items.is_empty() {
        return cx.ed.toasts.add(Tone::Info, "Select a thing first. Lights, water and the like take no effect");
    }
    cx.ed.edit(&format!("Give {name}"), |p| {
        items.iter().try_for_each(|i| match p.get(*i, "effect").is_some_and(|v| v.is_object()) {
            true => p.set(*i, "effect.name", json!(name)),
            false => p.set(*i, "effect", json!({ "name": name })),
        })
    });
}
/// Einmal in der Szene abspielen, ohne dass etwas im Text steht
fn set_off(cx: &mut Cx) {
    let d = EffectAt { name: cx.ed.effects.name.clone(), pos: viewport::ahead(cx), ..Default::default() };
    let r = cx.live.as_ref().map(|l| l.game.world.borrow_mut().play_effect(&d, None));
    match r {
        Some(Err(e)) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        _ if !cx.ed.prefs.realtime && !cx.ed.play.on() => {
            cx.ed.toasts.add(Tone::Info, "Time stands still: switch on moving wind, water and effects in the picture");
        }
        _ => {}
    }
}

/// Was nur dieser Bereich weiß
#[derive(Default)]
struct Sheet {
    /// Dazu gehört der Rest
    name: String,
    pick: Option<ThingId>,
    /// Nur diese Quelle in der Vorschau
    only: Option<usize>,
    /// So oft begann er von vorn
    nr: u32,
    paused: bool,
    /// Bruchteil der Zeit, in dem er läuft: 0 = ganz
    slow: usize,
}
const SPEEDS: [(f32, &str); 4] = [(1.0, "1×"), (0.5, "½×"), (0.2, "⅕×"), (0.05, "1⁄20×")];

impl Panel for Sheet {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        self.head(ui, cx);
        check(cx);
        let name = cx.ed.effects.name.clone();
        if name != self.name {
            *self = Self { name: name.clone(), nr: self.nr, slow: self.slow, ..Default::default() };
        }
        if let Some(w) = &cx.ed.effects.wrong {
            return widgets::empty(ui, icons::WARNING, "This file cannot be read", w);
        }
        let Some(text) = source(cx, &name).filter(|_| !name.is_empty()) else {
            let more = "Choose one above, or right click an effect in the library and take Change it";
            return widgets::empty(ui, icons::SPARKLE, "No effect is open", more);
        };
        let asset = Asset { kind: AssetKind::Effect, name: name.clone() };
        // Breit: Vorschau daneben, sonst darüber
        let all = ui.available_rect_before_wrap();
        let wide = all.width() > 620.0;
        let side =
            if wide { (all.width() * 0.45).min(all.height() - 60.0) } else { all.width().min(all.height() * 0.4) };
        let side = side.clamp(90.0, 480.0);
        let pic = Rect::from_min_size(all.min, vec2(if wide { side } else { all.width() }, side));
        let speed = if self.paused { 0.0 } else { SPEEDS[self.slow.min(SPEEDS.len() - 1)].0 };
        preview::running(ui, cx, &asset, Run { nr: self.nr, speed, only: self.only }, pic);
        let under = Rect::from_min_size(pic.left_bottom() + vec2(0.0, 3.0), vec2(pic.width(), 28.0));
        ui.scope_builder(UiBuilder::new().max_rect(under), |ui| self.transport(ui, cx));
        let rest = if wide { all.with_min_x(pic.right() + 10.0) } else { all.with_min_y(under.bottom() + 4.0) };
        ui.scope_builder(UiBuilder::new().max_rect(rest), |ui| {
            ScrollArea::vertical().auto_shrink(false).id_salt(&name).show(ui, |ui| self.content(ui, cx, &asset, &text));
        });
    }
}
impl Sheet {
    fn head(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let now = cx.ed.effects.name.clone();
            let w = (ui.available_width() - 60.0).clamp(80.0, 320.0);
            let new = ui.scope(|ui| {
                ui.set_width(w);
                pick::one(ui, cx, AssetKind::Effect, &now, true)
            });
            if let Some(name) = new.inner {
                cx.ed.effects = Open { name, ..Default::default() };
            }
            if widgets::mini(ui, icons::PLUS, "New effect").clicked() {
                cx.ed.run("effect.new");
            }
            if !now.is_empty() && widgets::mini(ui, icons::COPY, "Duplicate under a new name").clicked() {
                cx.ed.run("effect.copy");
            }
        });
        ui.add_space(4.0);
    }
    fn transport(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let (i, tip) = if self.paused { (icons::PLAY, "Go on") } else { (icons::PAUSE, "Stop here") };
            if widgets::mini(ui, i, tip).clicked() {
                self.paused ^= true;
            }
            if widgets::mini(ui, icons::ARROW_COUNTER_CLOCKWISE, "From the start").clicked() {
                (self.nr, self.paused) = (self.nr.wrapping_add(1), false);
            }
            for (k, (_, t)) in SPEEDS.iter().enumerate() {
                let on = self.slow == k;
                if ui.selectable_label(on, RichText::new(*t).size(11.5)).on_hover_text("Slow motion").clicked() {
                    self.slow = k;
                }
            }
            ui.add_space(6.0);
            let tip = "Set it off in the scene, where the camera looks";
            if widgets::mini(ui, icons::CROSSHAIR, tip).clicked() {
                cx.ed.run("effect.try");
            }
        });
    }
    fn content(&mut self, ui: &mut Ui, cx: &mut Cx, asset: &Asset, text: &str) {
        let about: Vec<&str> =
            text.lines().take_while(|l| l.starts_with('#')).map(|l| l.trim_matches(['#', ' '])).collect();
        if !about.is_empty() {
            ui.label(RichText::new(about.join(" ")).size(11.5).color(theme::WEAK));
        }
        used(ui, cx, asset);
        let own = cx.ed.effects.own;
        if !own {
            let t = format!("{}  Change it for this game", icons::PENCIL_SIMPLE);
            let tip = format!("It comes with the engine. This writes {}, which takes its place", file(&asset.name));
            if ui.button(t).on_hover_text(tip).clicked() {
                write(cx, &asset.name, text, &format!("Take over {}", asset.name));
            }
        }
        ui.add_space(3.0);
        let f = file(&asset.name);
        let all = parts::all(cx, &f, text);
        if own && !all.iter().any(|p| p.id.is_some() && p.id == self.pick) {
            self.pick = all.iter().find(|p| !p.kind.is_empty()).or(all.first()).and_then(|p| p.id);
        }
        parts::ui(ui, cx, self, &all);
        if !own {
            return;
        }
        ui.add_space(3.0);
        parts::add(ui, cx, self, &f, &all);
        ui.add_space(6.0);
        let Some(p) = all.iter().find(|p| p.id == self.pick) else { return };
        let Some(id) = p.id.filter(|id| cx.ed.docs.p.exists(*id)) else { return };
        form::show(ui, cx, &[id.into()], fields::of(&p.kind), "");
        ui.add_space(12.0);
    }
}
/// Eine Zeile: wie viele Dinge der Szene ihn haben
fn used(ui: &mut Ui, cx: &mut Cx, a: &Asset) {
    let n = cx.live.as_ref().map_or(0, |l| {
        let w = l.game.world.borrow();
        w.entities.iter().filter(|e| e.effect.as_ref().is_some_and(|d| d.name == a.name)).count()
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let t = match n {
            0 => "No thing of this scene has it".to_string(),
            n => format!("On {} in this scene", crate::edits::count(n)),
        };
        ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
        if n > 0 && widgets::mini(ui, icons::SELECTION_ALL, "Select them").clicked() {
            let all = uses(cx, a);
            cx.ed.select.set(all);
        }
        let some = !cx.ed.select.is_empty();
        if some && widgets::mini(ui, icons::HAND_ARROW_DOWN, "Give it to the selection").clicked() {
            give(cx, &a.name);
        }
    });
}

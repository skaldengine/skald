//! Fenster für Klänge vom Lager: Art, Härte, Größe und Raum aussuchen, den Rest macht `skald sound new`. Es bleibt
//! offen: ändern, noch einmal machen, anhören, bis es passt.
mod list;

use crate::{
    editor::{Ask, Cx},
    job::Job,
    log::{Level, post},
    theme::{self, strong},
    toast::Tone,
};
use egui::{
    Align, Align2, Button, Color32, Context, DragValue, Frame, Id, Key, Layout, Margin, Order, RichText, ScrollArea,
    Slider, Stroke, TextEdit, Ui, vec2,
};
use list::{Item, Sort, free, good, items};
use std::{
    path::Path,
    time::{Duration, Instant},
};

struct Stock {
    search: String,
    item: Item,
    name: String,
    /// Wer selbst einen Namen tippt, behält ihn auch bei einer anderen Art
    named: bool,
    seed: u32,
    hard: f32,
    size: f32,
    room: f32,
    /// Eigene Länge
    own: bool,
    secs: f32,
    versions: usize,
}
#[derive(Default)]
pub struct Desk {
    open: Option<Stock>,
    now: Option<(String, Sort, Job)>,
    /// Gleich zu hören, sobald das Programm die neue Datei kennt
    play: Option<(Instant, String)>,
}
impl Desk {
    pub fn open(&self) -> bool {
        self.open.is_some()
    }
}
enum Hit {
    Make,
    Close,
}
impl Stock {
    fn open(game: &Path) -> Self {
        let item = items().next().expect("the stock is never empty");
        let name = free(game, item.base);
        let (search, named, own) = (String::new(), false, false);
        Self { search, item, name, named, seed: 1, hard: 0.5, size: 1.0, room: 0.0, own, secs: 1.0, versions: 1 }
    }
    fn choose(&mut self, item: Item, game: &Path) {
        self.item = item;
        self.own = false;
        self.secs = item.secs.map_or(1.0, |s| s[0]);
        self.versions = item.versions.max(1);
        if !self.named {
            self.name = free(game, item.base);
        }
    }
    /// Der Auftrag, wie er in der Kommandozeile stünde
    fn args(&self) -> Vec<String> {
        let mut args: Vec<String> = ["sound", "new", &self.name, "--like", self.item.name].map(String::from).into();
        let mut add = |k: &str, v: String| args.extend([format!("--{k}"), v]);
        add("seed", self.seed.to_string());
        add("hard", self.hard.to_string());
        add("room", self.room.to_string());
        if self.item.sort != Sort::Piece {
            add("size", self.size.to_string());
        }
        if self.own && self.item.secs.is_some() {
            add("secs", self.secs.to_string());
        }
        if self.item.versions > 0 {
            add("versions", self.versions.to_string());
        }
        args
    }
    fn ui(&mut self, ui: &mut Ui, game: &Path, busy: bool) -> Option<Hit> {
        let mut hit = None;
        ui.set_width(540.0);
        ui.label(strong("New sound from stock").size(14.0).color(theme::BRIGHT));
        ui.add_space(4.0);
        ui.add(field(&mut self.search).desired_width(f32::INFINITY).hint_text("Search: door, rain, music …"));
        ui.add_space(4.0);
        // Die Knöpfe darunter müssen auch in einem niedrigen Fenster zu sehen sein
        let high = (ui.ctx().content_rect().height() - 320.0).clamp(120.0, 320.0);
        let word = self.search.trim().to_lowercase();
        ScrollArea::vertical().max_height(high).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for p in items() {
                let sort = ["", "Set. ", "Music. "][p.sort as usize];
                let text = format!("{}   {sort}{}", p.name, p.about);
                if !text.to_lowercase().contains(&word) {
                    continue;
                }
                let on = p.name == self.item.name;
                let ink = if on { theme::BRIGHT } else { theme::TEXT };
                let fill = if on { theme::SELECT } else { Color32::TRANSPARENT };
                let text = RichText::new(text).size(12.5).color(ink);
                if ui.add(Button::new(text).fill(fill).truncate()).clicked() {
                    self.choose(p, game);
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            label(ui, "Name");
            self.named |= ui.add(field(&mut self.name).desired_width(170.0)).changed();
            label(ui, "Seed");
            ui.add(DragValue::new(&mut self.seed).speed(0.1)).on_hover_text("Another number, another take");
            ui.add_enabled_ui(self.item.versions > 0, |ui| {
                label(ui, "Versions");
                ui.add(DragValue::new(&mut self.versions).range(1..=20).speed(0.05))
                    .on_hover_text("So many files take turns, so that it never sounds the same twice");
            });
        });
        ui.horizontal(|ui| {
            label(ui, "Hard");
            ui.add(Slider::new(&mut self.hard, 0.0..=1.0).max_decimals(2)).on_hover_text("0 is soft, 1 is bright");
            label(ui, "Room");
            let tip = "Reverberation in the file. Leave it at 0 where the scene computes its own";
            ui.add(Slider::new(&mut self.room, 0.0..=1.0).max_decimals(2)).on_hover_text(tip);
        });
        ui.horizontal(|ui| {
            ui.add_enabled_ui(self.item.sort != Sort::Piece, |ui| {
                label(ui, "Size");
                let s = Slider::new(&mut self.size, 0.25..=4.0).logarithmic(true).max_decimals(2);
                ui.add(s).on_hover_text("2 is twice as large: deeper and longer");
            });
            if let Some([_, lo, hi]) = self.item.secs {
                ui.checkbox(&mut self.own, "Length");
                let d = DragValue::new(&mut self.secs).range(lo..=hi).speed(0.02).max_decimals(2).suffix(" s");
                ui.add_enabled(self.own, d);
            }
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let make = Button::new(RichText::new("Make it").color(theme::ON_ACCENT)).fill(theme::ACCENT);
            let tip = if busy {
                "The last one is still being made"
            } else {
                "Allowed: letters a–z, digits, _ and -, no _2 at the end"
            };
            let ready = !busy && good(&self.name);
            if ui.add_enabled(ready, make.min_size(vec2(110.0, 26.0))).on_disabled_hover_text(tip).clicked() {
                hit = Some(Hit::Make);
            }
            if ui.add(Button::new("Close").min_size(vec2(84.0, 26.0))).clicked() {
                hit = Some(Hit::Close);
            }
        });
        hit
    }
}
fn field(t: &mut String) -> TextEdit<'_> {
    TextEdit::singleline(t).margin(Margin::symmetric(8, 5))
}
fn label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(theme::WEAK));
}
pub fn show(cx: &mut Cx) {
    cx.ed.sound.stock.open = Some(Stock::open(&cx.ed.root.game(&cx.ed.game)));
}
/// Einmal je Bild im Hauptfenster
pub fn step(ctx: &Context, cx: &mut Cx) {
    window(ctx, cx);
    let desk = &mut cx.ed.sound.stock;
    if let Some((_, _, job)) = &mut desk.now
        && let Some((good, out)) = job.done()
        && let Some((name, sort, _)) = desk.now.take()
    {
        made(ctx, cx, &name, sort, good, &out);
    }
    if let Some((_, name)) = cx.ed.sound.stock.play.take_if(|p| p.0 <= Instant::now()) {
        cx.ed.ask(Ask::Listen(name));
    }
}
fn window(ctx: &Context, cx: &mut Cx) {
    let Some(mut s) = cx.ed.sound.stock.open.take() else { return };
    let (game, busy) = (cx.ed.root.game(&cx.ed.game), cx.ed.sound.stock.now.is_some());
    let left = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)).then_some(Hit::Close);
    let area = egui::Area::new(Id::unique("sound stock")).order(Order::Foreground);
    let hit = area
        .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
        .show(ctx, |ui| {
            let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
            f.shadow(ui.visuals().window_shadow)
                .inner_margin(Margin::same(14))
                .show(ui, |ui| s.ui(ui, &game, busy))
                .inner
        })
        .inner;
    match left.or(hit) {
        Some(Hit::Close) => return,
        Some(Hit::Make) => {
            let args = s.args();
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            match Job::start(&cx.ed.root, &cx.ed.game, &args, ctx) {
                Ok(j) => {
                    cx.ed.toasts.add(Tone::Info, format!("Making {}", s.name));
                    cx.ed.sound.stock.now = Some((s.name.clone(), s.item.sort, j));
                }
                Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{} could not be started: {e:#}", s.name)),
            }
        }
        None => {}
    }
    cx.ed.sound.stock.open = Some(s);
}
fn made(ctx: &Context, cx: &mut Cx, name: &str, sort: Sort, good: bool, out: &str) {
    if !good {
        let last = out.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("no reason given");
        let text = format!("{name} could not be made: {}", last.trim_start_matches("Error: "));
        post(Level::Error, text.clone());
        return cx.ed.toasts.add(Tone::Bad, text);
    }
    cx.ed.library.again();
    let text = match sort {
        Sort::Sound => {
            // Die Dateien liegen schon da, das Programm liest sie aber erst beim nächsten Blick in den Ordner
            let wait = Duration::from_millis(700);
            cx.ed.sound.stock.play = Some((Instant::now() + wait, name.into()));
            ctx.request_repaint_after(wait);
            cx.ed.sound.sound = name.into();
            format!("Made {name}. Its rules are under Sounds")
        }
        Sort::Set => format!("Made {name}_…, one for each ground or material"),
        Sort::Piece => format!("Made {name}. music:play(\"{name}\") in a script starts it"),
    };
    cx.ed.toasts.add(Tone::Good, text);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_order_reads_like_a_command() {
        let nowhere = Path::new("nowhere");
        let item = |n: &str| items().find(|i| i.name == n).unwrap();
        let mut s = Stock::open(nowhere);
        s.choose(item("door_close"), nowhere);
        let same = "sound new door_close --like door_close --seed 1 --hard 0.5 --room 0 --size 1 --versions 3";
        assert_eq!(s.args().join(" "), same);
        s.choose(item("steps"), nowhere);
        assert_eq!(s.args().join(" "), "sound new step --like steps --seed 1 --hard 0.5 --room 0 --size 1");
        s.choose(item("dark"), nowhere);
        (s.own, s.secs) = (true, 20.0);
        assert_eq!(s.args().join(" "), "sound new dark --like dark --seed 1 --hard 0.5 --room 0 --secs 20");
    }
}

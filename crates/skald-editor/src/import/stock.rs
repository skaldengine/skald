//! Fenster für Dinge vom Lager: Art, Alter und Maße aussuchen, den Rest macht `skald model new`.
use super::{Task, field, window};
use crate::{
    editor::Cx,
    theme::{self, strong},
};
use egui::{Align, Button, Color32, Context, DragValue, Key, Layout, RichText, ScrollArea, Slider, Ui, vec2};
use skald_props::{ALL, MOST, Prop};
use std::path::Path;

pub struct Stock {
    search: String,
    kind: &'static Prop,
    name: String,
    /// Wer selbst einen Namen tippt, behält ihn auch bei einer anderen Art
    named: bool,
    seed: u32,
    wear: f32,
    size: [f32; 3],
    loose: bool,
}
enum Hit {
    Make,
    Close,
}
/// Name, unter dem noch nichts im Spiel steht
fn free(game: &Path, base: &str) -> String {
    let taken = |n: &str| {
        game.join("prefabs").join(format!("{n}.toml")).exists()
            || game.join("models").join(format!("{n}.skraw")).exists()
    };
    let more = (2..1000).map(|i| format!("{base}_{i}"));
    std::iter::once(base.to_string()).chain(more).find(|n| !taken(n)).unwrap_or_default()
}
impl Stock {
    pub fn open(game: &Path) -> Self {
        let kind = &ALL[0];
        Self {
            search: String::new(),
            kind,
            name: free(game, kind.name),
            named: false,
            seed: 1,
            wear: 0.4,
            size: kind.size,
            loose: false,
        }
    }
    fn choose(&mut self, kind: &'static Prop, game: &Path) {
        (self.kind, self.size) = (kind, kind.size);
        self.loose &= kind.kg > 0.0;
        if !self.named {
            self.name = free(game, kind.name);
        }
    }
    /// Der Auftrag, wie er in der Kommandozeile stünde
    fn task(&self) -> Task {
        let mut args: Vec<String> = ["model", "new", &self.name, "--like", self.kind.name].map(String::from).into();
        let size = self.size.map(|x| x.to_string()).join(",");
        args.extend(["--seed".into(), self.seed.to_string(), "--wear".into(), self.wear.to_string()]);
        args.extend(["--size".into(), size]);
        if self.loose {
            args.push("--loose".into());
        }
        Task { name: self.name.clone(), args, made: true }
    }
    fn ui(&mut self, ui: &mut Ui, game: &Path) -> Option<Hit> {
        let mut hit = None;
        ui.set_width(520.0);
        ui.label(strong("New model from stock").size(14.0).color(theme::BRIGHT));
        ui.add_space(4.0);
        ui.add(field(&mut self.search).hint_text("Search: barrel, stone, roof …"));
        ui.add_space(4.0);
        // Die Knöpfe darunter müssen auch in einem niedrigen Fenster zu sehen sein
        let high = (ui.ctx().content_rect().height() - 300.0).clamp(120.0, 320.0);
        let word = self.search.trim().to_lowercase();
        ScrollArea::vertical().max_height(high).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for p in ALL.iter().filter(|p| p.name.contains(&word) || p.about.to_lowercase().contains(&word)) {
                let on = p.name == self.kind.name;
                let text = RichText::new(format!("{}   {}", p.name, p.about)).size(12.5);
                let ink = if on { theme::BRIGHT } else { theme::TEXT };
                let fill = if on { theme::SELECT } else { Color32::TRANSPARENT };
                if ui.add(Button::new(text.color(ink)).fill(fill).truncate()).clicked() {
                    self.choose(p, game);
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            label(ui, "Name");
            self.named |= ui.add(field(&mut self.name).desired_width(170.0)).changed();
            label(ui, "Wear");
            ui.add(Slider::new(&mut self.wear, 0.0..=1.0).max_decimals(2)).on_hover_text("0 is new, 1 is old");
        });
        ui.horizontal(|ui| {
            label(ui, "Width, height, depth");
            for (x, usual) in self.size.iter_mut().zip(self.kind.size) {
                let d = DragValue::new(x).range(usual * self.kind.least..=usual * MOST).speed(usual * 0.01);
                ui.add(d.max_decimals(2).suffix(" m"));
            }
            label(ui, "Seed");
            ui.add(DragValue::new(&mut self.seed).speed(0.1)).on_hover_text("Another number, another piece");
            ui.add_enabled_ui(self.kind.kg > 0.0, |ui| ui.checkbox(&mut self.loose, "Loose"))
                .response
                .on_hover_text("Falls, rolls and can be pushed");
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let make = Button::new(RichText::new("Make it").color(theme::ON_ACCENT)).fill(theme::ACCENT);
            let good = skald_start::name_ok(&self.name);
            let tip = "Allowed in a name: letters a–z, digits, _ and -";
            if ui.add_enabled(good, make.min_size(vec2(110.0, 26.0))).on_disabled_hover_text(tip).clicked() {
                hit = Some(Hit::Make);
            }
            if ui.add(Button::new("Close").min_size(vec2(84.0, 26.0))).clicked() {
                hit = Some(Hit::Close);
            }
        });
        hit
    }
}
fn label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(theme::WEAK));
}
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut s) = cx.ed.import.stock.take() else { return };
    let game = cx.ed.root.game(&cx.ed.game);
    let left = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)).then_some(Hit::Close);
    match left.or(window(ctx, "stock", |ui| s.ui(ui, &game))) {
        Some(Hit::Make) => cx.ed.import.queue.push_back(s.task()),
        Some(Hit::Close) => {}
        None => cx.ed.import.stock = Some(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_order_reads_like_a_command() {
        let mut s = Stock::open(Path::new("nowhere"));
        s.choose(skald_props::find("table").unwrap(), Path::new("nowhere"));
        assert_eq!(s.name, "table");
        let t = s.task();
        assert_eq!(t.args.join(" "), "model new table --like table --seed 1 --wear 0.4 --size 1.7,0.76,0.85");
        s.named = true;
        s.choose(&ALL[0], Path::new("nowhere"));
        assert_eq!(s.name, "table");
    }
}
